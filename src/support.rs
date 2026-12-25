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
    BlockClick, BlockEntityOnLoadEvent, BlockEntityRef, BlockEntityShapes, BlockShapeKind,
    BlockState, ClientHost, CommandArgumentValue, Compound, ConfigPath, ContainerClickEvent,
    Direction, Flow, GameMode, Host, HostSide, HostTransaction, Identifier, InteractionResult,
    ItemStack, LevelRef, MenuButtonClickEvent, MenuButtonEvent, MenuButtonValidEvent, ModContainer,
    PlacementContext, PlacementSource, PlayerContainerCloseEvent, PlayerContainerOpenEvent,
    RightClickBlockEvent, RunModCommandEvent, Screen, ScreenClickEvent, ScreenDrawEvent,
    ScreenEvent, ServerHost, ServerTickEvent, ServerTickPhase, SoundSource, Tag, Text, TriState,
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

/// The options menu's type: `data/elevatorid/horizon/menu/options.json`. The
/// eighteen slots are the two item rows the chest encoding had (same indices,
/// same items), and the two data slots are the widget press counters the
/// screen shows.
pub const MENU_ID: &str = "elevatorid:options";

/// The menu's container slots, matching the menu declaration.
pub const MENU_SLOTS: usize = 18;

/// One open options menu's binding: the elevator's block position and the
/// dimension id. Kept after a close (a superseded window's close must not drop
/// the live binding) and overwritten on every open: one entry per player.
type MenuBinding = ([i32; 3], String);
type MenuMap = BTreeMap<u128, MenuBinding>;

/// Open options menus by player.
fn menus() -> &'static Mutex<MenuMap> {
    static MENUS: std::sync::OnceLock<Mutex<MenuMap>> = std::sync::OnceLock::new();
    MENUS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// The 18-slot container every elevator block declares: no face reaches it and
/// it opens the mod menu (upstream's `ElevatorBlockEntityBase` container).
pub fn options_container() -> ModContainer {
    ModContainer {
        slots: MENU_SLOTS,
        faces: std::array::from_fn(|_| Vec::new()),
        inputs: Vec::new(),
        outputs: Vec::new(),
        menu: Some(MENU_ID.to_owned()),
    }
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

/// A right click on an elevator: open its options menu through its block
/// entity (`PlayerRef::open_menu`, upstream's `useItemOn` else-branch
/// `openMenu`). The click is consumed.
pub fn open_elevator_menu(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    switches: &SwitchLocks,
) -> Option<InteractionResult> {
    let dimension = click.dimension.key().id();
    let level = host.level(dimension)?;
    let entity = host.block_entity(level, click.pos)?;
    let player = host.player(click.player)?;
    match player.open_menu(&mut *host, entity) {
        Ok(true) => {
            if let Some(options) = options_at(&*host, level, click.pos) {
                seed_menu_items(host, entity, options, &switches.snapshot());
            }
            Some(InteractionResult::SuccessServer)
        }
        _ => None,
    }
}

/// The elevator's options menu opened (through the block entity's
/// `block_container`): bind it to its player and seed its indicator items.
/// `player_container_open` fires whichever route opened the menu, including
/// the game's automatic block-container open during an integrated click where
/// `host.player` is not resolvable.
/// The elevator's options menu opened (through the block entity's
/// `block_container`): bind it to its player and seed its indicator items.
/// `player_container_open` fires whichever route opened the menu, including
/// the game's automatic block-container open during an integrated click where
/// `host.player` is not resolvable.
pub fn on_player_container_open(
    host: &mut dyn ServerHost,
    event: &PlayerContainerOpenEvent<'_>,
    switches: &SwitchLocks,
) {
    if event.menu != MENU_ID {
        return;
    }
    let Some(pos) = event.pos else {
        return;
    };
    menus()
        .lock()
        .expect("the options menu lock is held for one insert")
        .insert(event.player, (pos, event.dimension.to_owned()));
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let (Some(entity), Some(options)) = (
        host.block_entity(level, pos),
        options_at(&*host, level, pos),
    ) else {
        return;
    };
    seed_menu_items(host, entity, options, &switches.snapshot());
}

/// The options menu closed: drop its binding so a later container cannot be
/// mistaken for it.
pub fn on_player_container_close(event: &PlayerContainerCloseEvent<'_>) {
    if event.menu == MENU_ID {
        menus()
            .lock()
            .expect("the options menu lock is held for one remove")
            .remove(&event.player);
    }
}

/// A click on the options menu's item row: a toggle slot flips its option on
/// the bound elevator (state write per changed property) and the menu items are
/// redrawn; the click is taken so the indicator item is not picked up, and
/// clicks on the player's own inventory are left alone.
pub fn on_container_click(
    host: &mut dyn ServerHost,
    event: &ContainerClickEvent<'_>,
    switches: &SwitchLocks,
) -> Flow {
    if !menus()
        .lock()
        .expect("the options menu lock is held for one read")
        .contains_key(&event.player)
    {
        return Flow::Continue;
    }
    let Ok(index) = usize::try_from(event.slot) else {
        return Flow::Continue;
    };
    if index >= MENU_SLOTS {
        return Flow::Continue;
    }
    apply_menu_choice(host, event.player, index, switches);
    Flow::Cancel
}

/// Applies the options-menu choice at `index` (the GUI slot order: the seven
/// block-state slots, then the global switches) to the elevator bound to
/// `uuid`, then redraws the menu's item row. Both the slot clicks and the
/// widget button presses land here.
fn apply_menu_choice(host: &mut dyn ServerHost, uuid: u128, index: usize, switches: &SwitchLocks) {
    let Some((pos, dimension)) = menus()
        .lock()
        .expect("the options menu lock is held for one read")
        .get(&uuid)
        .cloned()
    else {
        return;
    };
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let Some(before) = options_at(&*host, level, pos) else {
        return;
    };
    if (7..=14).contains(&index) {
        // Slots 7-14 are the global switches (not block states): flip or
        // cycle the bound value, redraw, and persist the whole set.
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
        redraw_menu(host, uuid, before, &snapshot);
        persist_switches(host, &snapshot);
        return;
    }
    let Some(gui_slot) = GUI_SLOTS.get(index).copied() else {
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
    redraw_menu(host, uuid, after, &snapshot);
}

/// Sends the menu's indicator item row again for `options` (the mod menu's
/// slots are the block entity's own `Items`, not `open_menu`'s native slots).
fn redraw_menu(
    host: &mut dyn ServerHost,
    uuid: u128,
    options: ElevatorOptions,
    switches: &Switches,
) {
    let Some((pos, dimension)) = menus()
        .lock()
        .expect("the options menu lock is held for one read")
        .get(&uuid)
        .cloned()
    else {
        return;
    };
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    write_menu_items(host, entity, options, switches);
}

// ---- the mod menu's widget set: the menu Part, the block entity gates and the screen ----

/// A widget button press (the menu's Part): the id is one the screen sent, so
/// count it in data slot 1 and apply the same choice the slot clicks apply.
/// This is the hook the brief asserts a button click arrives as.
pub fn on_menu_button_click(
    host: &mut dyn ServerHost,
    event: &mut MenuButtonClickEvent<'_>,
    switches: &SwitchLocks,
) {
    let id = event.context.id;
    if !crate::widgets::valid_button(id) {
        return;
    }
    if let Some(entity) = event.entity.as_mut() {
        entity.data.resize(2, 0);
        entity.data[1] = entity.data[1].saturating_add(1);
    }
    let index = (id - 1) as usize;
    if index < crate::widgets::PRESS {
        apply_menu_choice(host, event.context.player, index, switches);
    }
}

/// The block entity's valid gate for a button press: only the ids the screen
/// sends are accepted, so an unknown id never reaches `menu_button`.
pub fn on_menu_button_valid(
    _host: &mut dyn ServerHost,
    event: &mut MenuButtonValidEvent<'_>,
) -> Flow {
    if crate::widgets::valid_button(event.context.id) {
        Flow::Continue
    } else {
        Flow::Cancel
    }
}

/// The block entity half of a button press: count it in data slot 0 (the
/// order valid -> button -> click is what the two counters show).
pub fn on_menu_button(_host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
    event.entity.data.resize(2, 0);
    event.entity.data[0] = event.entity.data[0].saturating_add(1);
}

/// The options screen's layout: the eighteen item slots where the chest
/// encoding had them (the harness clicks the same slot ids), the player
/// inventory below, and room under it for the widget grid.
fn options_screen() -> Screen {
    Screen {
        width: 176.0,
        height: 210.0,
        slots: (0..MENU_SLOTS)
            .map(|index| {
                Some([
                    8.0 + (index % 9) as f32 * 18.0,
                    18.0 + (index / 9) as f32 * 18.0,
                ])
            })
            .collect(),
        inventory_y: 84.0,
        inventory_x: 8.0,
        ..Default::default()
    }
}

/// The screen hook: the options layout of the elevator's menu.
pub fn elevator_screen(_host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
    Some(options_screen())
}

/// The screen draw hook: the widget buttons under the slots, the press
/// counters in the press button's label.
pub fn draw_options_screen(_host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
    let button = event.data.first().copied().unwrap_or(0).max(0) as u32;
    let click = event.data.get(1).copied().unwrap_or(0).max(0) as u32;
    let [ox, oy] = event.origin;
    for index in 0..crate::widgets::WIDGETS {
        let [x, y, w, h] = crate::widgets::widget_rect(index);
        let label = Text::literal(crate::widgets::label(index, button, click));
        let _ = event
            .draw
            .widget_button([ox + x, oy + y, w, h], &label, true, false);
    }
}

/// The screen click hook: a press outside the slots hits a widget and sends
/// its button id to the server (`ContainerButtonClick`).
pub fn click_options_screen(
    _host: &dyn ClientHost,
    event: &mut ScreenClickEvent<'_>,
) -> Option<i32> {
    crate::widgets::button_at(event.at)
}

/// The literal path of `/elevatorid widget`, without arguments.
pub fn is_widget_command(literals: &[String]) -> bool {
    literals == ["elevatorid", "widget"]
}

/// `/elevatorid widget <pos>`: the widget press counters saved on the block
/// entity at `pos` (the menu's data slots), for the harness readout.
pub fn describe_widget(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> Flow {
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return Flow::Continue;
    };
    let pos = *pos;
    let line = match event.command.dimension.id(&*host) {
        Some(dimension) => match host.level(&dimension) {
            Some(level) => match host.block_entity(level, pos) {
                Some(entity) => match entity.data_slots(&*host) {
                    Some(data) => crate::widgets::counter_line(
                        pos,
                        data.first().copied().unwrap_or(0),
                        data.get(1).copied().unwrap_or(0),
                    ),
                    None => format!(
                        "elevatorid widget {} {} {} = no data",
                        pos[0], pos[1], pos[2]
                    ),
                },
                None => format!(
                    "elevatorid widget {} {} {} = no block entity",
                    pos[0], pos[1], pos[2]
                ),
            },
            None => format!(
                "elevatorid widget {} {} {} = unloaded",
                pos[0], pos[1], pos[2]
            ),
        },
        None => "elevatorid widget = unknown dimension".to_owned(),
    };
    let _ = host.commands().feedback(Text::literal(line));
    Flow::Cancel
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

// ---- camouflage: the camo state's outline and collision published from the block entity ----

/// The elevator block entity type's id (declared in `register`).
pub const ELEVATOR_ENTITY: &str = "elevator";

/// The direction a click's face normal names, if it is one of the six.
fn direction_of(face: [i32; 3]) -> Option<Direction> {
    Direction::ALL
        .into_iter()
        .find(|direction| direction.normal() == face)
}

/// The camouflage state saved in `entity`'s data, or none.
fn saved_camo(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let data = entity.data(host)?;
    match Tag::Compound(data).get(crate::camo::CAMO_KEY)? {
        Tag::String(state) if !state.0.is_empty() => Some(state.to_string_lossy()),
        _ => None,
    }
}

/// The camouflage state saved on `entity`, for the harness readout.
fn camo_readout(host: &dyn Host, entity: BlockEntityRef) -> String {
    let camo = saved_camo(host, entity).unwrap_or_else(|| "none".to_owned());
    format!("camo {camo}")
}

/// The saved-data entry naming the camouflage state.
fn camo_data(state: &str) -> Compound {
    let mut data = Compound::new();
    data.insert(crate::camo::CAMO_KEY.into(), Tag::String(state.into()));
    data
}

/// Publish the boxes of `state` (or clear them with `state` none) on `entity`: the
/// block declares `shapes_from_block_entity`, so its block entity owns its outline
/// and collision (`BlockEntityRef::set_shapes`).
fn publish_camo(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    entity: BlockEntityRef,
    state: Option<BlockState>,
) {
    let shapes = state.map(|state| {
        let outline = level
            .block_shape(&*host, state, pos, BlockShapeKind::Outline)
            .unwrap_or_default();
        let collision = level
            .block_shape(&*host, state, pos, BlockShapeKind::Collision)
            .unwrap_or_default();
        BlockEntityShapes::new(outline, collision)
    });
    let _ = entity.set_shapes(host, shapes);
}

/// Adopt `state` as the elevator's camouflage: save it and publish its boxes.
fn adopt_camo(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    entity: BlockEntityRef,
    state: BlockState,
) {
    let Some(text) = host.block_state_string(state) else {
        return;
    };
    if entity.merge_data(&mut *host, camo_data(&text)).is_err() {
        return;
    }
    publish_camo(host, level, pos, entity, Some(state));
}

/// A right click on an elevator: adopt the held block item as camouflage or
/// open the options menu (upstream's `useItemOn` order; the adopt does not
/// consume the stack).
pub fn elevator_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    switches: &SwitchLocks,
) -> Option<InteractionResult> {
    let dimension = click.dimension.key().id();
    let level = host.level(dimension)?;
    let entity = host.block_entity(level, click.pos);
    // The clicking player by uuid: the acting player is None in a single-player
    // integrated server's click (measured), and this part runs for that click too.
    // The shift-key flag and the crouching pose (vanilla's `isShiftKeyDown` reads
    // the pose on a server player) feed the placement context below.
    let clicking = host.player(click.player);
    let sneaking = clicking.is_some_and(|player| {
        let entity = player.entity();
        let shift = entity.is_shift_key_down(&*host).unwrap_or(false);
        let crouching = entity.is_crouching(&*host).unwrap_or(false);
        shift || crouching
    });
    // The held block's placement state at the clicked cell, as upstream's
    // FakeUseContext asks for it.
    let mut candidate = None;
    if let Some(stack) = click.stack
        && let Some(block) = host.item_block(stack.item())
        && let Some(face) = direction_of(click.hit.face)
    {
        let rotation = clicking.and_then(|player| player.entity().rotation(&*host));
        let mut context = PlacementContext::new(
            mod_api::BlockPos::new(click.pos[0], click.pos[1], click.pos[2]),
            face,
            Some(stack.item()),
        );
        if let Some([yaw, pitch]) = rotation {
            context.source = PlacementSource::Player {
                yaw,
                pitch,
                sneaking,
            };
        }
        candidate = level
            .state_for_placement(&mut *host, block, &context)
            .ok()
            .flatten();
    }
    // Upstream's validity is not air, not an elevator, a non-empty collision and
    // RenderShape.MODEL; the pin has no render-shape query, so an empty visual
    // shape stands in for an invisible block.
    let adoptable = if let Some(state) = candidate {
        let block_id = state.block().id(&*host);
        let collision = level
            .block_shape(&*host, state, click.pos, BlockShapeKind::Collision)
            .unwrap_or_default();
        let visual = level
            .block_shape(&*host, state, click.pos, BlockShapeKind::Visual)
            .unwrap_or_default();
        crate::camo::adoptable(&block_id, collision.is_empty(), visual.is_empty())
    } else {
        false
    };
    match crate::camo::decide(adoptable) {
        crate::camo::CamoAction::Adopt => match (entity, candidate) {
            (Some(entity), Some(state)) => {
                adopt_camo(host, level, click.pos, entity, state);
                Some(InteractionResult::SuccessServer)
            }
            _ => open_elevator_menu(host, click, switches),
        },
        crate::camo::CamoAction::Menu => open_elevator_menu(host, click, switches),
    }
}

/// A block entity loaded: the shapes are saved with it, and this makes the saved
/// camouflage state authoritative (server side; the client gets them with the
/// block entity's update).
pub fn on_elevator_load(host: HostSide<'_>, event: &mut BlockEntityOnLoadEvent) {
    let HostSide::Server(host) = host else {
        return;
    };
    let state = saved_camo(&*host, event.entity).and_then(|text| host.block_state_id(&text));
    publish_camo(host, event.level, event.pos, event.entity, state);
    seed_loaded_menu_items(host, event);
}

/// Puts the indicator items back into the block entity's own container when a
/// saved elevator loads (the block's container items live in the block entity,
/// so a relaunch starts them empty).
fn seed_loaded_menu_items(host: &mut dyn ServerHost, event: &BlockEntityOnLoadEvent) {
    let Some(options) = options_at(&*host, event.level, event.pos) else {
        return;
    };
    let Some(nbt) = event.entity.data(&*host) else {
        return;
    };
    let switches = load_switches_from_nbt(&nbt);
    seed_menu_items(host, event.entity, options, &switches);
}

/// Reads the saved server-config switches from the elevator block entity's NBT
/// (`Switches` compound), defaulting to the upstream values.
fn load_switches_from_nbt(nbt: &Compound) -> Switches {
    let mut switches = Switches::default();
    let Some(saved) = Tag::Compound(nbt.clone()).get(SWITCHES_KEY).cloned() else {
        return switches;
    };
    for (key, slot) in [
        ("use_xp", &mut switches.use_xp),
        ("same_color", &mut switches.same_color),
        ("precision", &mut switches.precision),
        ("reset_pitch_normal", &mut switches.reset_pitch_normal),
        (
            "reset_pitch_directional",
            &mut switches.reset_pitch_directional,
        ),
    ] {
        if let Some(Tag::Byte(value)) = saved.get(key) {
            *slot = *value != 0;
        }
    }
    for (key, slot) in [
        ("xp_amount", &mut switches.xp_amount),
        ("range", &mut switches.range),
        ("activation", &mut switches.activation),
    ] {
        if let Some(Tag::Int(value)) = saved.get(key) {
            *slot = *value;
        }
    }
    switches
}

/// Writes the indicator items of `options` and `switches` to the block entity's
/// 18 declared container slots (the mod menu's slots are those items), and
/// saves the switches beside the camo state for a relaunch.
fn seed_menu_items(
    host: &mut dyn ServerHost,
    entity: BlockEntityRef,
    options: ElevatorOptions,
    switches: &Switches,
) {
    let mut saved = Compound::new();
    saved.insert("use_xp".into(), Tag::Byte(i8::from(switches.use_xp)));
    saved.insert("xp_amount".into(), Tag::Int(switches.xp_amount));
    saved.insert(
        "same_color".into(),
        Tag::Byte(i8::from(switches.same_color)),
    );
    saved.insert("range".into(), Tag::Int(switches.range));
    saved.insert("precision".into(), Tag::Byte(i8::from(switches.precision)));
    saved.insert("activation".into(), Tag::Int(switches.activation));
    saved.insert(
        "reset_pitch_normal".into(),
        Tag::Byte(i8::from(switches.reset_pitch_normal)),
    );
    saved.insert(
        "reset_pitch_directional".into(),
        Tag::Byte(i8::from(switches.reset_pitch_directional)),
    );
    let _ = entity.merge_data(&mut *host, {
        let mut data = Compound::new();
        data.insert(SWITCHES_KEY.into(), Tag::Compound(saved));
        data
    });
    write_menu_items(host, entity, options, switches);
}

/// Writes `gui_items` into the block entity's declared item slots in one
/// transaction (used on open, load and every redraw).
fn write_menu_items(
    host: &mut dyn ServerHost,
    entity: BlockEntityRef,
    options: ElevatorOptions,
    switches: &Switches,
) {
    let items = gui_items(host, options, switches);
    let _ = host.transaction(|host, tx| -> Result<(), ()> {
        for (index, stack) in items.into_iter().enumerate() {
            let _ = entity.set_item_slot(host, tx, index as u32, stack);
        }
        Ok(())
    });
}

/// The saved-data key of the server-config switches kept beside the camo state.
const SWITCHES_KEY: &str = "Switches";

/// The literal path of `/elevatorid shape <pos>`, without arguments.
pub fn is_shape_command(literals: &[String]) -> bool {
    literals == ["elevatorid", "shape"]
}

/// `/elevatorid shape <pos>`: the block's outline and collision boxes as the game
/// answers them there (a block entity's published shapes included), for the
/// harness readout.
pub fn describe_shape(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> Flow {
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return Flow::Continue;
    };
    let pos = *pos;
    let line = match event.command.dimension.id(&*host) {
        Some(dimension) => match host.level(&dimension) {
            Some(level) => match level.block_state(&*host, pos) {
                Some(state) => {
                    let outline = level
                        .block_shape(&*host, state, pos, BlockShapeKind::Outline)
                        .unwrap_or_default();
                    let collision = level
                        .block_shape(&*host, state, pos, BlockShapeKind::Collision)
                        .unwrap_or_default();
                    let line = crate::camo::shape_line(pos, &collision, &outline);
                    let readout = host
                        .block_entity(level, pos)
                        .map(|entity| camo_readout(&*host, entity))
                        .unwrap_or_else(|| "camo none".to_owned());
                    format!("{line} {readout}")
                }
                None => format!(
                    "elevatorid shape {} {} {} = unloaded",
                    pos[0], pos[1], pos[2]
                ),
            },
            None => format!(
                "elevatorid shape {} {} {} = no level",
                pos[0], pos[1], pos[2]
            ),
        },
        None => "elevatorid shape = unknown dimension".to_owned(),
    };
    let _ = host.commands().feedback(Text::literal(line));
    Flow::Cancel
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
