//! Game-side glue for ElevatorMod: the travel queue, the column reads and the player teleport.
//!
//! The rules themselves live in [`crate::runtime`] and [`crate::arrival`] (pure, no `mod_api`
//! types). This module is the adapter: a jump or a sneak press queues a travel for one player's
//! UUID, and at the end of a running server tick the queue is drained — the player's column is
//! read through its level handle, the planner picks the target, and the player is moved with the
//! SDK's teleport, turned to the target's facing when the target is directional, keeping its
//! horizontal motion (vertical stopped) and playing the teleport sound at the target.
//!
//! The move happens in `server_tick`, not in the input hook, because a player hook runs with that
//! guest's state swapped in; a tick hook is where the game lets a mod move a player.

use std::collections::BTreeMap;
use std::sync::Mutex;

use mod_api::{
    BlockClick, BlockShapeKind, ConfigPath, GameMode, Host, Identifier, InteractionResult,
    ItemStack, LevelRef, MenuClickedEvent, MenuReplace, MenuSlotBacking, RightClickBlockEvent,
    ServerHost, ServerTickEvent, ServerTickPhase, SoundSource, Text, TriState,
};

use crate::arrival::{
    CONFIG_FILE, ElevatorOptions, Facing, GuiSlot, Look, Switches, XP_COST, activation_allows,
    activation_item, arrival_velocity, arrival_with, config_text, gui_click, gui_slot_item,
    gui_slot_visible, next_activation, next_range, next_xp_amount, precision_item, range_item,
    reset_pitch_item, same_color_item, suffocates, use_xp_item, within_range, xp_amount_item,
    xp_drain,
};
use crate::runtime::{Target, World, is_elevator, plan, travel_position};
/// One tick of cooldown between a player's travels. Upstream has none, but a held jump would
/// otherwise climb again on landing at the target (the retired 0.1.0 bundle's constant).
pub const COOLDOWN_TICKS: u64 = 10;

/// The global switches' locks (upstream's server config, GUI-encoded): one
/// lock per persisted value, snapshot-read per tick/menu draw.
#[derive(Clone)]
pub struct SwitchLocks {
    pub use_xp: std::sync::Arc<Mutex<bool>>,
    pub xp_amount: std::sync::Arc<Mutex<i32>>,
    pub same_color: std::sync::Arc<Mutex<bool>>,
    pub range: std::sync::Arc<Mutex<i32>>,
    pub precision: std::sync::Arc<Mutex<bool>>,
    pub activation: std::sync::Arc<Mutex<i32>>,
    pub reset_pitch_normal: std::sync::Arc<Mutex<bool>>,
    pub reset_pitch_directional: std::sync::Arc<Mutex<bool>>,
}

impl SwitchLocks {
    pub fn new() -> Self {
        let defaults = Switches::default();
        Self {
            use_xp: std::sync::Arc::new(Mutex::new(defaults.use_xp)),
            xp_amount: std::sync::Arc::new(Mutex::new(defaults.xp_amount)),
            same_color: std::sync::Arc::new(Mutex::new(defaults.same_color)),
            range: std::sync::Arc::new(Mutex::new(defaults.range)),
            precision: std::sync::Arc::new(Mutex::new(defaults.precision)),
            activation: std::sync::Arc::new(Mutex::new(defaults.activation)),
            reset_pitch_normal: std::sync::Arc::new(Mutex::new(defaults.reset_pitch_normal)),
            reset_pitch_directional: std::sync::Arc::new(Mutex::new(
                defaults.reset_pitch_directional,
            )),
        }
    }

    /// The persisted values as one snapshot.
    pub fn snapshot(&self) -> Switches {
        Switches {
            use_xp: *self
                .use_xp
                .lock()
                .expect("the use-xp lock is held for one read"),
            xp_amount: *self
                .xp_amount
                .lock()
                .expect("the xp-amount lock is held for one read"),
            same_color: *self
                .same_color
                .lock()
                .expect("the same-color lock is held for one read"),
            range: *self
                .range
                .lock()
                .expect("the range lock is held for one read"),
            precision: *self
                .precision
                .lock()
                .expect("the precision lock is held for one read"),
            activation: *self
                .activation
                .lock()
                .expect("the activation lock is held for one read"),
            reset_pitch_normal: *self
                .reset_pitch_normal
                .lock()
                .expect("the reset-pitch-normal lock is held for one read"),
            reset_pitch_directional: *self
                .reset_pitch_directional
                .lock()
                .expect("the reset-pitch-directional lock is held for one read"),
        }
    }

    /// Replaces every value (config load).
    pub fn restore(&self, switches: Switches) {
        *self
            .use_xp
            .lock()
            .expect("the use-xp lock is held for one load") = switches.use_xp;
        *self
            .xp_amount
            .lock()
            .expect("the xp-amount lock is held for one load") = switches.xp_amount;
        *self
            .same_color
            .lock()
            .expect("the same-color lock is held for one load") = switches.same_color;
        *self
            .range
            .lock()
            .expect("the range lock is held for one load") = switches.range;
        *self
            .precision
            .lock()
            .expect("the precision lock is held for one load") = switches.precision;
        *self
            .activation
            .lock()
            .expect("the activation lock is held for one load") = switches.activation;
        *self
            .reset_pitch_normal
            .lock()
            .expect("the reset-pitch-normal lock is held for one load") =
            switches.reset_pitch_normal;
        *self
            .reset_pitch_directional
            .lock()
            .expect("the reset-pitch-directional lock is held for one load") =
            switches.reset_pitch_directional;
    }
}

impl Default for SwitchLocks {
    fn default() -> Self {
        Self::new()
    }
}

/// The origin the planner finds: the first elevator at most
/// `ACTIVATION_RANGE` cells below the feet block (the frozen planner's
/// scan window), as the activation/range gates measure against.
fn origin_below(world: &mut impl World, feet: f64) -> Option<i32> {
    let feet_block = feet.floor() as i32;
    for offset in 0..crate::runtime::ACTIVATION_RANGE {
        let y = feet_block - offset;
        if world.block(y).is_some_and(|name| is_elevator(&name)) {
            return Some(y);
        }
    }
    None
}

/// The sound a ride plays at its target block, as upstream's server half does.
pub const TELEPORT_SOUND: &str = "elevatorid:teleport";

/// Plan the ride the queue will actually take, with the same-colour switch.
fn plan_live(world: &mut impl World, feet: f64, up: bool, same_color: bool) -> Option<Target> {
    plan(world, feet, up, same_color)
}

/// The travels queued this tick, and when each player last travelled.
#[derive(Default)]
pub struct Travel {
    /// A queued travel: true = jump (up), false = sneak (down).
    pending: BTreeMap<u128, bool>,
    /// The server tick of each player's last teleport.
    last_teleport: BTreeMap<u128, u64>,
}

impl Travel {
    /// Queue one travel. A second edge before the tick is drained replaces the first: the queue is
    /// keyed by player, so one press is one travel.
    pub fn queue(&mut self, player: u128, up: bool) {
        self.pending.insert(player, up);
    }

    /// Take everything queued, in UUID order, leaving the queue empty.
    pub fn take(&mut self) -> Vec<(u128, bool)> {
        std::mem::take(&mut self.pending).into_iter().collect()
    }

    /// Whether `player` may travel at `tick`, given its last travel.
    pub fn ready(&self, player: u128, tick: u64) -> bool {
        self.last_teleport
            .get(&player)
            .is_none_or(|last| tick.saturating_sub(*last) >= COOLDOWN_TICKS)
    }

    /// Remember that `player` travelled at `tick`.
    pub fn record(&mut self, player: u128, tick: u64) {
        self.last_teleport.insert(player, tick);
    }
}

/// A player jumped from the ground: queue the ride up. This is the server's exact jump edge, so a
/// jump clipped by a low ceiling is still one.
pub fn on_jump(travel: &Mutex<Travel>, host: &dyn Host, player: u128) {
    if is_spectator(host, player) {
        return;
    }
    lock(travel).queue(player, true);
}

/// A player's sneaking flag changed: only the press (down) queues a ride down, not the release.
pub fn on_sneak(travel: &Mutex<Travel>, host: &dyn Host, player: u128, sneaking: bool) {
    if !sneaking || is_spectator(host, player) {
        return;
    }
    lock(travel).queue(player, false);
}

/// At the end of a running server tick, ride every queued travel.
pub fn on_server_tick(
    travel: &Mutex<Travel>,
    switches: &SwitchLocks,
    host: &mut dyn ServerHost,
    event: &ServerTickEvent<'_>,
) {
    let switches = switches.snapshot();
    let ServerTickPhase::ServerTickEnd { world_running } = event.phase else {
        return;
    };
    if !world_running {
        return;
    }
    let tick = event.context.tick.get();
    let queued = lock(travel).take();
    for (uuid, up) in queued {
        if !lock(travel).ready(uuid, tick) {
            continue;
        }
        let Some(player) = host.player(uuid) else {
            continue;
        };
        if player.game_mode(host) == Some(GameMode::Spectator) {
            continue;
        }
        let entity = player.entity();
        let Some([x, feet, z]) = entity.position(host) else {
            continue;
        };
        let Some(level) = entity.level(host) else {
            continue;
        };
        let rotation = entity.rotation(host);
        let block_x = x.floor() as i32;
        let block_z = z.floor() as i32;
        let (target, origin_y) = {
            // The column is the player's own level, which the server is ticking: its block reads
            // and collision boxes are live here (a parked level answers neither reliably).
            let mut column = Column {
                host,
                level,
                x: block_x,
                z: block_z,
            };
            let origin_y = origin_below(&mut column, feet);
            let target = plan_live(&mut column, feet, up, switches.same_color);
            (target, origin_y)
        };
        let Some(target) = target else {
            continue;
        };
        // Activation/range gates (upstream ElevatorHandler.java:56,79): the
        // origin must sit within the activation window below the feet and
        // the ride within the configured range.
        let Some(origin_y) = origin_y else {
            continue;
        };
        let feet_block = feet.floor() as i32;
        if !activation_allows(feet_block - origin_y, switches.activation)
            || !within_range(origin_y, target.elevator_y, switches.range)
        {
            continue;
        }
        // XP gate (upstream TeleportPacket.java:52-63): when useXP is on and the
        // rider is not creative, charge XP_POINTS_AMOUNT points before the move;
        // a rider who cannot pay does not ride. Creative rides are free.
        if switches.use_xp && player.game_mode(host) != Some(GameMode::Creative) {
            let Some(exp) = player.experience(host) else {
                continue;
            };
            let needed = player.xp_needed_for_next_level(host).unwrap_or(0);
            let progress_points = (exp.progress * needed as f32).round() as i32;
            let amount = switches.xp_amount.max(XP_COST);
            match xp_drain(exp.level, progress_points, amount) {
                Some((new_level, new_progress)) => {
                    // The pin's writes are level-wise and progress-wise (the
                    // absolute-total setter keeps both), so charge by draining:
                    // set the level if it fell, then the in-level points.
                    if new_level != exp.level {
                        player.set_experience_levels(host, new_level);
                    }
                    player.set_experience_points(host, new_progress);
                }
                None => {
                    let _ = host
                        .commands()
                        .feedback(Text::literal("You do not have enough XP to use elevators"));
                    continue;
                }
            }
        }
        // The SDK's teleport `/tp`s as a command does and turns when given an angle: a plain
        // landing keeps the view (pass the player's own angles through), a directional one turns
        // to the target's facing and levels the pitch, as upstream's server half does.
        let pos = if switches.precision {
            travel_position(block_x, block_z, target.feet_y)
        } else {
            [x, target.feet_y, z]
        };
        let landing = landing_look(
            level,
            host,
            [block_x, target.elevator_y, block_z],
            rotation,
            switches.reset_pitch_normal,
            switches.reset_pitch_directional,
        );
        // Upstream then keeps the horizontal motion and stops the vertical
        // (`TeleportPacket.java:88`); `/tp` drops the motion, so capture it before
        // the move and put the arrival motion back on the player after it.
        let motion = entity.velocity(host);
        if entity.teleport_to(host, pos, landing) {
            if let Some(before) = motion {
                player.set_velocity(host, arrival_velocity(before));
            }
            // The ride interrupts any fall the player was in: upstream zeroes
            // the vertical motion (`TeleportPacket.java:91`) and places the
            // player exactly on the target's top, but no teleport path resets
            // the fall distance, so a mid-fall sneak ride would land still
            // carrying that fall's damage. Forget it on arrival (gate:
            // evidence/elevatorid-falldist/falldist-gate.log).
            entity.reset_fall_distance(host);
            // Upstream plays its teleport sound at the target block
            // (`TeleportPacket.java:93`, BLOCKS source); the carried
            // `elevatorid:teleport` event is the package's own sound.
            level.play_sound(
                host,
                TELEPORT_SOUND,
                [
                    f64::from(block_x),
                    f64::from(target.elevator_y),
                    f64::from(block_z),
                ],
                SoundSource::Blocks,
                1.0,
                1.0,
            );
            lock(travel).record(uuid, tick);
        }
    }
}

/// The view the teleport should leave the player with on the elevator at `at`.
///
/// The two states are read from the block itself, block-local (`LevelRef::block_property`), so
/// this works at `ServerTickEnd` where the level can be parked. A directional elevator with a
/// facing that does not parse keeps the view rather than inventing a direction.
fn landing_look(
    level: LevelRef,
    host: &dyn Host,
    at: [i32; 3],
    rotation: Option<[f32; 2]>,
    reset_pitch_normal: bool,
    reset_pitch_directional: bool,
) -> Option<[f32; 2]> {
    let [yaw, pitch] = rotation?;
    let directional = level.block_property(host, at, "directional").as_deref() == Some("true");
    let facing = if directional {
        level
            .block_property(host, at, "facing")
            .as_deref()
            .and_then(Facing::parse)
    } else {
        None
    };
    let look = arrival_with(
        facing,
        Look { yaw, pitch },
        reset_pitch_normal,
        reset_pitch_directional,
    );
    Some([look.yaw, look.pitch])
}

/// Whether the player is a spectator, whom upstream does not move.
fn is_spectator(host: &dyn Host, player: u128) -> bool {
    host.player(player)
        .and_then(|player| player.game_mode(host))
        == Some(GameMode::Spectator)
}

/// The travel queue's lock. A hook body never panics while holding it, so poison is a bug.
fn lock(travel: &Mutex<Travel>) -> std::sync::MutexGuard<'_, Travel> {
    travel.lock().expect("the travel queue's lock is poisoned")
}

/// One block column around the player, read through its level handle.
struct Column<'a> {
    host: &'a dyn Host,
    level: LevelRef,
    x: i32,
    z: i32,
}

impl World for Column<'_> {
    fn block(&mut self, y: i32) -> Option<String> {
        self.level
            .block(self.host, [self.x, y, self.z])
            .map(|key| key.id(self.host))
    }

    fn suffocating(&mut self, y: i32) -> bool {
        // `BlockBehaviour.Properties.isSuffocating` as the pin registers it
        // (`horizon-client/src/mobs/suffocation.rs::bind`): the block's own rule
        // (glass and leaves never, farmland always, a piston only retracted, a
        // shulker as closed), else `#minecraft:causes_suffocation` and the union
        // of the collision boxes covering the cell
        // (`horizon-world/src/suffocation.rs`).
        let at = [self.x, y, self.z];
        let Some(key) = self.level.block(self.host, at) else {
            return false;
        };
        let name = key.id(self.host);
        let Some(state) = self.level.block_state(self.host, at) else {
            return false;
        };
        let tag = "minecraft:causes_suffocation";
        let in_causes_suffocation = self.host.block_in_tag(key, tag).unwrap_or(false);
        let extended = self.level.block_property(self.host, at, "extended");
        let extended = extended.as_deref() == Some("true");
        let shape = self
            .level
            .block_shape(self.host, state, at, BlockShapeKind::Collision);
        let boxes = shape.unwrap_or_default();
        suffocates(&name, in_causes_suffocation, extended, &boxes)
    }
}

/// The sixteen elevator blocks (full ids; `block_key` does not prefix ours),
/// for attaching the options part.
pub const ELEVATOR_BLOCKS: [&str; 16] = [
    "elevatorid:elevator_white",
    "elevatorid:elevator_orange",
    "elevatorid:elevator_magenta",
    "elevatorid:elevator_light_blue",
    "elevatorid:elevator_yellow",
    "elevatorid:elevator_lime",
    "elevatorid:elevator_pink",
    "elevatorid:elevator_gray",
    "elevatorid:elevator_light_gray",
    "elevatorid:elevator_cyan",
    "elevatorid:elevator_purple",
    "elevatorid:elevator_blue",
    "elevatorid:elevator_brown",
    "elevatorid:elevator_green",
    "elevatorid:elevator_red",
    "elevatorid:elevator_black",
];

/// The options menu's title (upstream's container title, lang
/// `screen.elevatorid.elevator`).
pub const GUI_TITLE: &str = "Elevator Options";

/// The menu slots in order: directional, hide-arrow, facing cycle, reset-camo.
const GUI_SLOTS: [GuiSlot; 7] = [
    GuiSlot::Directional,
    GuiSlot::HideArrow,
    GuiSlot::FacingNorth,
    GuiSlot::FacingEast,
    GuiSlot::FacingSouth,
    GuiSlot::FacingWest,
    GuiSlot::ResetCamo,
];

/// One open menu's binding: window id, block position, dimension id.
type MenuBinding = (i32, [i32; 3], String);
type MenuMap = BTreeMap<u128, MenuBinding>;

/// Open options menus by player.
fn menus() -> &'static Mutex<MenuMap> {
    static MENUS: std::sync::OnceLock<Mutex<MenuMap>> = std::sync::OnceLock::new();
    MENUS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// The options an elevator at `pos` currently shows, read from its states.
fn options_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<ElevatorOptions> {
    Some(ElevatorOptions {
        directional: level.block_property(host, pos, "directional").as_deref() == Some("true"),
        show_arrow: level.block_property(host, pos, "show_arrow").as_deref() != Some("false"),
        facing: level
            .block_property(host, pos, "facing")
            .as_deref()
            .and_then(Facing::parse)
            .unwrap_or(Facing::North),
    })
}

/// The menu's items for `options`: the four block-state toggle slots plus
/// the global use-XP toggle (slot 4) over a 1-row chest.
fn gui_items(
    host: &dyn ServerHost,
    options: ElevatorOptions,
    switches: &Switches,
) -> Vec<Option<ItemStack>> {
    let mut items: Vec<Option<ItemStack>> = vec![None; 18];
    let put = |index: usize, id: &str, items: &mut Vec<Option<ItemStack>>| {
        if let Ok(parsed) = Identifier::parse(id)
            && let Some(key) = host.item_key(&parsed)
        {
            items[index] = Some(ItemStack::of(key));
        }
    };
    for (index, slot) in GUI_SLOTS.iter().enumerate() {
        if gui_slot_visible(*slot, options) {
            put(index, gui_slot_item(*slot, options), &mut items);
        }
    }
    put(7, use_xp_item(switches.use_xp), &mut items);
    put(8, xp_amount_item(switches.xp_amount), &mut items);
    put(9, same_color_item(switches.same_color), &mut items);
    put(10, range_item(switches.range), &mut items);
    put(11, precision_item(switches.precision), &mut items);
    put(12, activation_item(switches.activation), &mut items);
    put(
        13,
        reset_pitch_item(switches.reset_pitch_normal),
        &mut items,
    );
    put(
        14,
        reset_pitch_item(switches.reset_pitch_directional),
        &mut items,
    );
    items
}

/// A right click on an elevator: open its options menu (upstream's
/// `useItemOn` else-branch `openMenu`). The click is consumed.
pub fn open_elevator_menu(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    switches: &SwitchLocks,
) -> Option<InteractionResult> {
    let dimension = click.dimension.key().id();
    let level = host.level(dimension)?;
    let options = options_at(host, level, click.pos)?;
    let snapshot = switches.snapshot();
    let window = match host.open_menu(
        click.player,
        2,
        Text::literal(GUI_TITLE),
        gui_items(host, options, &snapshot),
        MenuReplace::CloseFirst,
    ) {
        Ok(Some(window)) => window,
        _ => return None,
    };
    menus()
        .lock()
        .expect("the options menu lock is held for one insert")
        .insert(click.player, (window, click.pos, dimension.to_owned()));
    Some(InteractionResult::SuccessServer)
}

/// A menu click: a Native toggle slot flips its option on the bound elevator
/// (state write per changed property) and the menu redraws; anything else is
/// ignored, so the player's own inventory in the window is untouched.
pub fn on_menu_clicked(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    switches: &SwitchLocks,
) {
    let bound = menus()
        .lock()
        .expect("the options menu lock is held for one read")
        .get(&event.uuid)
        .cloned();
    let Some((window, pos, dimension)) = bound else {
        return;
    };
    if window != event.window {
        return;
    }
    let Some(menu) = host.menu(event.uuid, window) else {
        return;
    };
    let Ok(slot) = usize::try_from(event.slot) else {
        return;
    };
    let Some(MenuSlotBacking::Native(index)) = menu.slot_backing(host, slot) else {
        return;
    };
    if (7..=14).contains(&index) {
        // Slots 7-14 are the global switches (not block states): flip or
        // cycle the bound value, redraw, and persist the whole set.
        let Some(level) = host.level(&dimension) else {
            return;
        };
        let Some(before) = options_at(host, level, pos) else {
            return;
        };
        match index {
            7 => {
                let mut guard = switches
                    .use_xp
                    .lock()
                    .expect("the use-xp lock is held for one toggle");
                *guard = !*guard;
            }
            8 => {
                let mut guard = switches
                    .xp_amount
                    .lock()
                    .expect("the xp-amount lock is held for one cycle");
                *guard = next_xp_amount(*guard);
            }
            9 => {
                let mut guard = switches
                    .same_color
                    .lock()
                    .expect("the same-color lock is held for one toggle");
                *guard = !*guard;
            }
            10 => {
                let mut guard = switches
                    .range
                    .lock()
                    .expect("the range lock is held for one cycle");
                *guard = next_range(*guard);
            }
            11 => {
                let mut guard = switches
                    .precision
                    .lock()
                    .expect("the precision lock is held for one toggle");
                *guard = !*guard;
            }
            12 => {
                let mut guard = switches
                    .activation
                    .lock()
                    .expect("the activation lock is held for one cycle");
                *guard = next_activation(*guard);
            }
            13 => {
                let mut guard = switches
                    .reset_pitch_normal
                    .lock()
                    .expect("the reset-pitch-normal lock is held for one toggle");
                *guard = !*guard;
            }
            _ => {
                let mut guard = switches
                    .reset_pitch_directional
                    .lock()
                    .expect("the reset-pitch-directional lock is held for one toggle");
                *guard = !*guard;
            }
        }
        let snapshot = switches.snapshot();
        let _ = host.menu_set_items(event.uuid, window, gui_items(host, before, &snapshot));
        persist_switches(host, &snapshot);
        return;
    }
    let Some(gui_slot) = GUI_SLOTS.get(index).copied() else {
        return;
    };
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let Some(before) = options_at(host, level, pos) else {
        return;
    };
    let Some(after) = gui_click(gui_slot, before) else {
        return;
    };
    if after.directional != before.directional {
        host.set_block_property(
            pos,
            "directional",
            if after.directional { "true" } else { "false" },
        );
    }
    if after.show_arrow != before.show_arrow {
        host.set_block_property(
            pos,
            "show_arrow",
            if after.show_arrow { "true" } else { "false" },
        );
    }
    if after.facing != before.facing {
        host.set_block_property(pos, "facing", after.facing.name());
    }
    let snapshot = switches.snapshot();
    let _ = host.menu_set_items(event.uuid, window, gui_items(host, after, &snapshot));
}

/// The literal path of `/elevatorid xp`, without arguments.
pub fn is_xp_command(literals: &[String]) -> bool {
    literals == ["elevatorid", "xp"]
}

/// Writes the global switches to the mod's server config file, so they
/// survive a restart (the game writes the default when missing and hands
/// the text back through `config_loading`/`config_reloading`).
pub fn persist_switches(host: &dyn ServerHost, switches: &Switches) {
    if let Ok(path) = ConfigPath::new(CONFIG_FILE) {
        let _ = host
            .config_files()
            .write(&path, config_text(switches).as_bytes());
    }
}

/// What `/elevatorid xp` answers for `player`: the parsed balance the harness
/// asserts charges against (ctl state carries no XP fields).
pub fn describe_xp(host: &dyn Host, player: mod_api::PlayerRef, amount: i32) -> String {
    match player.experience(host) {
        Some(exp) => {
            let needed = player.xp_needed_for_next_level(host).unwrap_or(0);
            let progress_points = (exp.progress * needed as f32).round() as i32;
            format!(
                "elevatorid xp = {} (level {}, progress {}, amount {})",
                exp.total, exp.level, progress_points, amount
            )
        }
        None => "elevatorid xp = unreadable".to_owned(),
    }
}

/// A menu close: forget the binding, but only for the window it named — a
/// superseded window's close (CloseFirst reopening) must not drop the live one.
pub fn on_menu_closed(event: &mod_api::MenuClosedEvent) {
    let mut menus = menus()
        .lock()
        .expect("the options menu lock is held for one forget");
    if menus
        .get(&event.uuid)
        .is_some_and(|(window, _, _)| *window == event.window)
    {
        menus.remove(&event.uuid);
    }
}

/// Lets a click on an elevator reach its part while sneaking: the game's
/// sneak skip would otherwise eat the click before the part is asked
/// (upstream's GUI opens on a sneaking click too).
pub fn elevator_use_while_sneaking(
    host: &mut dyn ServerHost,
    event: &mut RightClickBlockEvent<'_>,
) {
    let click = event.click;
    let Some(level) = host.level(click.dimension.key().id()) else {
        return;
    };
    let Some(block) = level.block(&*host, click.pos) else {
        return;
    };
    if block.id(&*host).starts_with("elevatorid:") {
        *event.use_block = TriState::True;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAYER: u128 = 7;

    #[test]
    fn a_queued_travel_is_taken_once() {
        let mut travel = Travel::default();
        travel.queue(PLAYER, true);
        assert_eq!(travel.take(), vec![(PLAYER, true)]);
        assert!(travel.take().is_empty());
    }

    #[test]
    fn a_repeat_edge_before_the_tick_is_one_travel() {
        let mut travel = Travel::default();
        travel.queue(PLAYER, true);
        travel.queue(PLAYER, false);
        assert_eq!(travel.take(), vec![(PLAYER, false)], "the last edge wins");
    }

    #[test]
    fn travels_are_taken_in_uuid_order() {
        let mut travel = Travel::default();
        travel.queue(9, true);
        travel.queue(3, false);
        assert_eq!(travel.take(), vec![(3, false), (9, true)]);
    }

    #[test]
    fn a_travel_waits_out_the_cooldown() {
        let mut travel = Travel::default();
        assert!(travel.ready(PLAYER, 0), "no travel yet");
        travel.record(PLAYER, 100);
        assert!(
            !travel.ready(PLAYER, 109),
            "9 ticks later is inside the cooldown"
        );
        assert!(
            travel.ready(PLAYER, 110),
            "10 ticks later is the first allowed tick"
        );
    }

    #[test]
    fn one_players_cooldown_does_not_block_another() {
        let mut travel = Travel::default();
        travel.record(PLAYER, 100);
        assert!(travel.ready(8, 101));
    }

    /// A column with the given `(y, block)` entries and nothing suffocating.
    struct Column(Vec<(i32, &'static str)>);

    impl World for Column {
        fn block(&mut self, y: i32) -> Option<String> {
            Some(
                self.0
                    .iter()
                    .find(|(at, _)| *at == y)
                    .map_or("minecraft:air", |(_, name)| *name)
                    .to_owned(),
            )
        }
        fn suffocating(&mut self, _: i32) -> bool {
            false
        }
    }

    /// The live ride must land on the origin's colour, not on the first elevator in the column:
    /// a red landing between two white ones is someone else's floor.
    #[test]
    fn the_live_ride_lands_on_the_same_colour_and_skips_another() {
        let mut column = Column(vec![
            (63, "elevatorid:elevator_white"),
            (66, "elevatorid:elevator_red"),
            (69, "elevatorid:elevator_white"),
        ]);
        assert_eq!(
            plan_live(&mut column, 64.0, true, true).map(|target| target.elevator_y),
            Some(69),
            "the red elevator at 66 must be skipped"
        );
        assert_eq!(
            plan_live(&mut column, 64.0, false, true).map(|target| target.elevator_y),
            None,
            "nothing of the same colour is below"
        );
    }
}
