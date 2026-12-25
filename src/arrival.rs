//! The look a ride leaves the player with.
//!
//! Upstream's server half (`TeleportPacket.java:71-77`) touches the player's view in exactly two
//! places: a **directional** target elevator replaces the yaw with its own `facing`, and the pitch
//! is levelled; a plain elevator keeps both angles. The two config switches behind that are
//! `resetPitchDirectional` (default `true`) and `resetPitchNormal` (default `false`,
//! `Config.java:53-58`).
//!
//! This module is the rule alone: no `mod_api` types, so it is unit-tested here and the glue only
//! reads the target block's `directional`/`facing` states and hands them over.
//!
//! It also carries the suffocation test the target scan asks: upstream's `isValidPos` is
//! `!above.isSuffocating(...)` (`TeleportPacket.java:133-135`), and a block's suffocation is its
//! own registered predicate (the default: in `#minecraft:causes_suffocation` and covering the
//! cell), not merely a full collision shape.

/// `resetPitchDirectional`: a directional landing levels the pitch (upstream default).
pub const RESET_PITCH_DIRECTIONAL: bool = true;

/// `resetPitchNormal`: a plain landing keeps the pitch the player arrived with (upstream default).
pub const RESET_PITCH_NORMAL: bool = false;

/// `SHOW_ARROW`'s default: a directional elevator shows its arrow unless the
/// options screen hid it (upstream `ElevatorBlockBase.java:57`).
pub const SHOW_ARROW_DEFAULT: bool = true;

/// Whether an elevator draws its arrow: only a directional one that has not
/// hidden it (upstream `ElevatorBakedModel.java:71`).
pub fn arrow_shown(directional: bool, show_arrow: bool) -> bool {
    directional && show_arrow
}

/// The arrow quad's corners in texels (from, to in x/z), rotated to `facing`:
/// the carried model lays one horizontal quad just above the block in its
/// south half, and upstream rotates it by the facing yaw around the centre.
/// `useXP`'s default: rides are free unless the operator turns the charge on
/// (upstream `Config.java:54-56`).
pub const USE_XP_DEFAULT: bool = false;

/// The XP charge per ride, in experience **points** (upstream
/// `XPPointsAmount`, default 1, `Config.java:58-60` — not levels).
pub const XP_COST: i32 = 1;

/// The `(level, progress points)` after an XP-gated ride charges `cost`
/// points, or None when the rider cannot pay: upstream affords when the
/// in-level progress points cover the cost or the player holds any level at
/// all (`TeleportPacket.java:52-55`), borrowing levels as vanilla's point
/// removal does (points needed per level as `xp_needed` below).
pub fn xp_drain(level: i32, progress_points: i32, cost: i32) -> Option<(i32, i32)> {
    if progress_points - cost < 0 && level <= 0 {
        return None;
    }
    let mut remaining = progress_points - cost;
    let mut lvl = level;
    while remaining < 0 && lvl > 0 {
        lvl -= 1;
        remaining += xp_needed(lvl);
    }
    Some((lvl, remaining.max(0)))
}

/// The experience points needed to fill `level` (`getXpNeededForNextLevel`).
pub fn xp_needed(level: i32) -> i32 {
    if level >= 30 {
        (level - 30) * 9 + 112
    } else if level >= 15 {
        (level - 15) * 5 + 37
    } else {
        level * 2 + 7
    }
}

/// The selectable XP amounts per ride, in cycle order (the GUI encoding of
/// upstream's `XPPointsAmount` config int, default 1).
pub const XP_AMOUNTS: [i32; 3] = [1, 5, 10];

/// The next amount in the cycle after `current` (wrapping 10 -> 1; an
/// unknown value resets to the upstream default 1).
pub fn next_xp_amount(current: i32) -> i32 {
    match current {
        1 => 5,
        5 => 10,
        _ => XP_COST,
    }
}

/// The GUI item for the amount slot's current selection.
pub fn xp_amount_item(amount: i32) -> &'static str {
    match amount {
        5 => "minecraft:gold_nugget",
        10 => "minecraft:emerald",
        _ => "minecraft:iron_nugget",
    }
}

/// The GUI item for the global use-XP toggle's current state.
pub fn use_xp_item(use_xp: bool) -> &'static str {
    if use_xp {
        "minecraft:experience_bottle"
    } else {
        "minecraft:stick"
    }
}

/// The mod's server-config file name in `config/` (the pin's
/// `Config::new(id, Server, ..)` default naming).
pub const CONFIG_FILE: &str = "elevatorid-server.toml";

/// The selectable ride ranges, in cycle order (a subset of upstream's
/// `range` config int 3..4064, `Config.java:26-28`, GUI-encoded).
pub const RANGE_VALUES: [i32; 3] = [3, 12, 384];
/// Upstream's `range` default (`Config.java:28`).
pub const RANGE_DEFAULT: i32 = 384;
/// The selectable activation ranges, in cycle order (bounded by the frozen
/// planner's 6-cell origin scan; upstream allows 1..64, `Config.java:30-32`).
pub const ACTIVATION_VALUES: [i32; 3] = [1, 2, 6];
/// Upstream's `activationRange` default.
pub const ACTIVATION_DEFAULT: i32 = 6;
/// The live same-colour default: shipped behaviour (the registry entry
/// promises same-colour travel), deviating from upstream's off default
/// (`Config.java:22-24`).
pub const LIVE_SAME_COLOR_DEFAULT: bool = true;
/// Upstream's `precisionTarget` default (`Config.java:34-36`).
pub const PRECISION_DEFAULT: bool = true;

/// The global switches persisted in the server config file: upstream's
/// `useXP`/`XPPointsAmount`/`sameColor`/`range`/`activationRange`/
/// `precisionTarget`, GUI-encoded. Defaults preserve shipped behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switches {
    pub use_xp: bool,
    pub xp_amount: i32,
    pub same_color: bool,
    pub range: i32,
    pub precision: bool,
    pub activation: i32,
    pub reset_pitch_normal: bool,
    pub reset_pitch_directional: bool,
}

impl Default for Switches {
    fn default() -> Self {
        Self {
            use_xp: USE_XP_DEFAULT,
            xp_amount: XP_COST,
            same_color: LIVE_SAME_COLOR_DEFAULT,
            range: RANGE_DEFAULT,
            precision: PRECISION_DEFAULT,
            activation: ACTIVATION_DEFAULT,
            reset_pitch_normal: RESET_PITCH_NORMAL,
            reset_pitch_directional: RESET_PITCH_DIRECTIONAL,
        }
    }
}

/// The GUI item for a reset-pitch toggle's current state.
pub fn reset_pitch_item(on: bool) -> &'static str {
    if on {
        "minecraft:spyglass"
    } else {
        "minecraft:clock"
    }
}

/// The view a ride lands with under explicit pitch switches (upstream
/// `TeleportPacket.java:75-77`): a directional target turns to its facing,
/// and each kind levels the pitch only when its switch is on.
pub fn arrival_with(
    facing: Option<Facing>,
    current: Look,
    reset_pitch_normal: bool,
    reset_pitch_directional: bool,
) -> Look {
    let (yaw, reset_pitch) = match facing {
        Some(facing) => (facing.yaw(), reset_pitch_directional),
        None => (current.yaw, reset_pitch_normal),
    };
    Look {
        yaw,
        pitch: if reset_pitch { 0.0 } else { current.pitch },
    }
}

/// The config file text for the global switches.
pub fn config_text(switches: &Switches) -> String {
    let bool_text = |value: bool| if value { "true" } else { "false" };
    format!(
        "use_xp = {}\nxp_amount = {}\nsame_color = {}\nrange = {}\nprecision = {}\nactivation = {}\nreset_pitch_normal = {}\nreset_pitch_directional = {}\n",
        bool_text(switches.use_xp),
        switches.xp_amount,
        bool_text(switches.same_color),
        switches.range,
        bool_text(switches.precision),
        switches.activation,
        bool_text(switches.reset_pitch_normal),
        bool_text(switches.reset_pitch_directional)
    )
}

/// Parses config text into the switches: missing or unparsable keys keep
/// the defaults; out-of-cycle values reset to their defaults.
pub fn parse_config(text: &str) -> Switches {
    let mut switches = Switches::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "use_xp" => switches.use_xp = value == "true",
            "xp_amount" => {
                switches.xp_amount = value
                    .parse::<i32>()
                    .ok()
                    .filter(|amount| XP_AMOUNTS.contains(amount))
                    .unwrap_or(XP_COST);
            }
            "same_color" => switches.same_color = value == "true",
            "range" => {
                switches.range = value
                    .parse::<i32>()
                    .ok()
                    .filter(|range| RANGE_VALUES.contains(range))
                    .unwrap_or(RANGE_DEFAULT);
            }
            "precision" => switches.precision = value == "true",
            "activation" => {
                switches.activation = value
                    .parse::<i32>()
                    .ok()
                    .filter(|activation| ACTIVATION_VALUES.contains(activation))
                    .unwrap_or(ACTIVATION_DEFAULT);
            }
            "reset_pitch_normal" => switches.reset_pitch_normal = value == "true",
            "reset_pitch_directional" => switches.reset_pitch_directional = value == "true",
            _ => {}
        }
    }
    switches
}

/// The next range in the cycle (wrapping 384 -> 3; unknown resets to 384).
pub fn next_range(current: i32) -> i32 {
    match current {
        3 => 12,
        12 => 384,
        384 => 3,
        _ => RANGE_DEFAULT,
    }
}

/// The next activation range in the cycle (wrapping 6 -> 1; unknown -> 6).
pub fn next_activation(current: i32) -> i32 {
    match current {
        1 => 2,
        2 => 6,
        6 => 1,
        _ => ACTIVATION_DEFAULT,
    }
}

/// The GUI item for the range slot's current selection.
pub fn range_item(range: i32) -> &'static str {
    match range {
        3 => "minecraft:flint",
        12 => "minecraft:iron_ingot",
        _ => "minecraft:ender_pearl",
    }
}

/// The GUI item for the activation slot's current selection.
pub fn activation_item(activation: i32) -> &'static str {
    match activation {
        1 => "minecraft:tripwire_hook",
        2 => "minecraft:lantern",
        _ => "minecraft:beacon",
    }
}

/// The GUI item for the same-colour toggle's current state.
pub fn same_color_item(same_color: bool) -> &'static str {
    if same_color {
        "minecraft:lime_dye"
    } else {
        "minecraft:gray_dye"
    }
}

/// The GUI item for the precision-target toggle's current state.
pub fn precision_item(precision: bool) -> &'static str {
    if precision {
        "minecraft:spyglass"
    } else {
        "minecraft:clock"
    }
}

/// Whether a ride from `origin_y` to `target_y` is within `range`
/// (upstream breaks its scan beyond `range`, `ElevatorHandler.java:56`).
pub fn within_range(origin_y: i32, target_y: i32, range: i32) -> bool {
    (target_y - origin_y).abs() <= range
}

/// Whether an origin found `offset` cells below the feet block activates
/// at `activation` (upstream checks offsets `0..activation`).
pub fn activation_allows(offset: i32, activation: i32) -> bool {
    offset >= 0 && offset < activation
}

/// One elevator's options, as its GUI shows them: the three block states the
/// options screen writes (upstream's checkboxes and facing controller).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElevatorOptions {
    pub directional: bool,
    pub show_arrow: bool,
    pub facing: Facing,
}

/// One menu slot of the options GUI, in slot order (upstream widget order:
/// directional toggle, hide-arrow toggle, the four absolute facing buttons,
/// reset camouflage). There is no cycle slot upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSlot {
    Directional,
    HideArrow,
    FacingNorth,
    FacingEast,
    FacingSouth,
    FacingWest,
    ResetCamo,
}

impl GuiSlot {
    /// The facing this slot sets, for the four facing buttons.
    pub fn facing(self) -> Option<Facing> {
        match self {
            Self::FacingNorth => Some(Facing::North),
            Self::FacingEast => Some(Facing::East),
            Self::FacingSouth => Some(Facing::South),
            Self::FacingWest => Some(Facing::West),
            Self::Directional | Self::HideArrow | Self::ResetCamo => None,
        }
    }
}

/// What a click on `slot` does to `options`: the new options, or None for a
/// slot that cannot act (the hide-arrow and facing widgets exist only on a
/// directional elevator upstream, and reset-camouflage is blocked with camo).
/// A facing slot sets its facing absolutely, order-independent.
pub fn gui_click(slot: GuiSlot, options: ElevatorOptions) -> Option<ElevatorOptions> {
    match slot {
        GuiSlot::Directional => Some(ElevatorOptions {
            directional: !options.directional,
            ..options
        }),
        GuiSlot::HideArrow if options.directional => Some(ElevatorOptions {
            show_arrow: !options.show_arrow,
            ..options
        }),
        GuiSlot::FacingNorth | GuiSlot::FacingEast | GuiSlot::FacingSouth | GuiSlot::FacingWest
            if options.directional =>
        {
            Some(ElevatorOptions {
                facing: slot.facing()?,
                ..options
            })
        }
        GuiSlot::HideArrow
        | GuiSlot::FacingNorth
        | GuiSlot::FacingEast
        | GuiSlot::FacingSouth
        | GuiSlot::FacingWest
        | GuiSlot::ResetCamo => None,
    }
}

/// Whether a menu slot's widget is shown at all. Upstream shows the hide-arrow
/// checkbox and the four facing buttons only while the elevator is directional
/// (`ElevatorScreen.java:64-70`), and the directional checkbox and the
/// reset-camouflage button always; the chest-menu encoding shows a hidden
/// widget as an empty slot.
pub fn gui_slot_visible(slot: GuiSlot, options: ElevatorOptions) -> bool {
    // Upstream always shows the directional checkbox and the reset button; the
    // hide-arrow checkbox and the facing controller exist only while directional.
    let always_shown = matches!(slot, GuiSlot::Directional | GuiSlot::ResetCamo);
    always_shown || options.directional
}

/// The item id each slot shows for `options` (the chest-menu encoding of the
/// upstream widgets: compass/stick for directional, arrow/barrier for the
/// arrow's visibility, the facing's dye — barrier on the current facing's
/// inactive button — and barrier for the inert reset slot).
pub fn gui_slot_item(slot: GuiSlot, options: ElevatorOptions) -> &'static str {
    match slot {
        GuiSlot::Directional => {
            if options.directional {
                "minecraft:compass"
            } else {
                "minecraft:stick"
            }
        }
        GuiSlot::HideArrow => {
            if options.show_arrow {
                "minecraft:arrow"
            } else {
                "minecraft:barrier"
            }
        }
        GuiSlot::FacingNorth | GuiSlot::FacingEast | GuiSlot::FacingSouth | GuiSlot::FacingWest => {
            if slot.facing() == Some(options.facing) {
                "minecraft:barrier"
            } else {
                match slot {
                    GuiSlot::FacingNorth => "minecraft:red_dye",
                    GuiSlot::FacingEast => "minecraft:yellow_dye",
                    GuiSlot::FacingSouth => "minecraft:green_dye",
                    GuiSlot::FacingWest => "minecraft:blue_dye",
                    _ => unreachable!("facing slots only"),
                }
            }
        }
        GuiSlot::ResetCamo => "minecraft:barrier",
    }
}

/// The arrow face's texture rotation for `facing`, in degrees: the carried
/// model's 270 points the glyph south on its rest quad, and each facing turn
/// rotates the texture with the quad so the glyph points along the facing.
pub fn arrow_texture_rotation(facing: Facing) -> u16 {
    // Measured in game (probe5/6): texture rotation r points the glyph at
    // yaw r+90 (270->south, 90->north, 0->west), so point along the facing.
    ((facing.yaw() as i32 + 270).rem_euclid(360)) as u16
}

pub fn arrow_quad(facing: Facing) -> ([f32; 2], [f32; 2]) {
    // The carried arrow model's quad in its south-facing rest pose.
    let from = [5.0, 10.0];
    let to = [11.0, 16.0];
    let centre = [8.0, 8.0];
    // Quarter turns by the facing yaw (exact, no trig): south 0, west 90,
    // north 180, east 270 — (x, z) -> (x cos + z sin, -x sin + z cos).
    let rotate = |point: [f32; 2]| {
        let rel = [point[0] - centre[0], point[1] - centre[1]];
        let turned = match facing {
            Facing::South => rel,
            Facing::West => [rel[1], -rel[0]],
            Facing::North => [-rel[0], -rel[1]],
            Facing::East => [-rel[1], rel[0]],
        };
        [centre[0] + turned[0], centre[1] + turned[1]]
    };
    let a = rotate(from);
    let b = rotate(to);
    (
        [a[0].min(b[0]), a[1].min(b[1])],
        [a[0].max(b[0]), a[1].max(b[1])],
    )
}

/// One of the four horizontal directions a directional elevator can face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    North,
    South,
    West,
    East,
}

impl Facing {
    /// The direction a state value spells (`north`, `south`, `west`, `east`), or None for
    /// anything else: an unreadable state must not invent a direction.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "north" => Some(Self::North),
            "south" => Some(Self::South),
            "west" => Some(Self::West),
            "east" => Some(Self::East),
            _ => None,
        }
    }

    /// The state value that spells this facing (the inverse of `parse`).
    pub fn name(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::South => "south",
            Self::West => "west",
            Self::East => "east",
        }
    }

    /// The yaw that faces this way, as vanilla's `Direction.toYRot` gives it
    /// (south 0, west 90, north 180, east 270).
    pub fn yaw(self) -> f32 {
        match self {
            Self::South => 0.0,
            Self::West => 90.0,
            Self::North => 180.0,
            Self::East => 270.0,
        }
    }
}

/// A player's view, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub yaw: f32,
    pub pitch: f32,
}

/// The view a ride lands with. `facing` is `Some` when the target elevator is directional, and
/// `None` for a plain one, which keeps the view it arrived with.
pub fn arrival(facing: Option<Facing>, current: Look) -> Look {
    arrival_with(facing, current, RESET_PITCH_NORMAL, RESET_PITCH_DIRECTIONAL)
}

/// The motion a ride leaves the player with, in blocks a tick.
///
/// Upstream's server half (`TeleportPacket.java:88`) multiplies the delta
/// movement by `(1, 0, 1)` after the teleport: the horizontal motion the player
/// arrived with is kept exactly and the vertical is stopped, so the landing
/// does not launch or drop the player. The SDK's teleport moves a player as
/// `/tp` does and drops that motion, so the glue captures the velocity before
/// the move and re-applies this rule after it. A non-finite component cannot
/// be set (`PlayerRef::set_velocity` refuses the whole call), so it reads as
/// stopped rather than failing the ride's motion.
pub fn arrival_velocity(before: [f64; 3]) -> [f64; 3] {
    let kept = |axis: f64| if axis.is_finite() { axis } else { 0.0 };
    [kept(before[0]), 0.0, kept(before[2])]
}

/// The suffocation predicate vanilla registers for one block family, as the
/// pin's `mobs::suffocation::bind` (a port of `Blocks`' registrations) spells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuffocationRule {
    /// Suffocates whatever its shape: `dirt_path`, `farmland`, `mud`, `soul_sand`.
    Always,
    /// Never suffocates: glass, leaves, `mangrove_roots`, moving pistons.
    Never,
    /// Suffocates only while retracted: `piston`, `sticky_piston`.
    NotExtendedPiston,
    /// Suffocates only while closed: shulker boxes.
    ClosedShulker,
    /// The default: in `#minecraft:causes_suffocation` and covering the cell.
    TaggedFullCollision,
}

/// The rule the pin registers for `name` (a full block id).
pub fn suffocation_rule(name: &str) -> SuffocationRule {
    // `horizon-client/src/mobs/suffocation.rs::bind` at 7ec3f5b, a port of `Blocks`'
    // registrations: it matches vanilla names, so any other namespace keeps the default.
    let Some(name) = name.strip_prefix("minecraft:") else {
        return SuffocationRule::TaggedFullCollision;
    };
    match name {
        "dirt_path" | "farmland" | "mud" | "soul_sand" => SuffocationRule::Always,
        "piston" | "sticky_piston" => SuffocationRule::NotExtendedPiston,
        "mangrove_roots" | "moving_piston" => SuffocationRule::Never,
        _ if name.ends_with("_leaves")
            || name == "glass"
            || name == "tinted_glass"
            || name.ends_with("_stained_glass")
            || name == "copper_grate"
            || name.ends_with("_copper_grate") =>
        {
            SuffocationRule::Never
        }
        _ if name == "shulker_box" || name.ends_with("_shulker_box") => {
            SuffocationRule::ClosedShulker
        }
        _ => SuffocationRule::TaggedFullCollision,
    }
}

/// Whether `boxes` together cover the whole cell, `[0,1]` on every axis.
///
/// Vanilla's `isSuffocating` compares the collision shape with the full block
/// by XOR: the *union* of the boxes must be the cube, not one box
/// (`horizon-world/src/suffocation.rs` joins them). A shape's boxes come from
/// the pin's greedy decomposition, which merges the union into maximal boxes.
pub fn covers_the_cell(boxes: &[[f64; 6]]) -> bool {
    // Vanilla compares the shape with the full cube by XOR
    // (`horizon-world/src/suffocation.rs`): every point of `[0,1]^3` is covered and
    // no box reaches outside it. The boxes of one shape share their boundaries, so
    // the union is constant between them: one point per elementary cell (its
    // centre) decides coverage exactly.
    let inside = boxes.iter().all(|b| {
        b.iter().all(|&v| (0.0..=1.0).contains(&v)) && b[0] < b[3] && b[1] < b[4] && b[2] < b[5]
    });
    if boxes.is_empty() || !inside {
        return false;
    }
    let axis = |lo: usize, hi: usize| {
        let mut values = vec![0.0, 1.0];
        for b in boxes {
            values.extend([b[lo], b[hi]]);
        }
        values.sort_by(f64::total_cmp);
        values.dedup();
        values
    };
    let (xs, ys, zs) = (axis(0, 3), axis(1, 4), axis(2, 5));
    for x in xs.windows(2) {
        for y in ys.windows(2) {
            for z in zs.windows(2) {
                let centre = [
                    (x[0] + x[1]) / 2.0,
                    (y[0] + y[1]) / 2.0,
                    (z[0] + z[1]) / 2.0,
                ];
                let covered = boxes.iter().any(|b| {
                    b[0] <= centre[0]
                        && centre[0] <= b[3]
                        && b[1] <= centre[1]
                        && centre[1] <= b[4]
                        && b[2] <= centre[2]
                        && centre[2] <= b[5]
                });
                if !covered {
                    return false;
                }
            }
        }
    }
    true
}

/// Whether the cell holding `name` suffocates an entity, from the block's id,
/// its `#minecraft:causes_suffocation` membership, its `extended` state (pistons)
/// and its collision boxes.
pub fn suffocates(
    name: &str,
    in_causes_suffocation: bool,
    extended: bool,
    boxes: &[[f64; 6]],
) -> bool {
    match suffocation_rule(name) {
        SuffocationRule::Always => true,
        SuffocationRule::Never => false,
        SuffocationRule::NotExtendedPiston => !extended,
        // Read from the elevator's column, a shulker box counts as closed, as the pin's own
        // `state_suffocating` says (a box seen open there is rare enough).
        SuffocationRule::ClosedShulker => true,
        SuffocationRule::TaggedFullCollision => in_causes_suffocation && covers_the_cell(boxes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARRIVING: Look = Look {
        yaw: 33.0,
        pitch: 40.0,
    };

    #[test]
    fn a_plain_elevator_keeps_the_view() {
        assert_eq!(
            arrival(None, ARRIVING),
            ARRIVING,
            "a non-directional elevator must not turn or level the player"
        );
    }

    #[test]
    fn a_directional_elevator_turns_you_to_its_face_and_levels_the_pitch() {
        let yaw = |facing| arrival(Some(facing), ARRIVING).yaw;
        assert_eq!(yaw(Facing::South), 0.0);
        assert_eq!(yaw(Facing::West), 90.0);
        assert_eq!(yaw(Facing::North), 180.0);
        assert_eq!(yaw(Facing::East), 270.0);
        assert_eq!(
            arrival(Some(Facing::East), ARRIVING).pitch,
            0.0,
            "resetPitchDirectional is on: the pitch is levelled"
        );
    }

    #[test]
    fn the_angle_you_jumped_with_does_not_move_a_directional_landing() {
        let from_north = Look {
            yaw: 179.0,
            pitch: -12.0,
        };
        let from_south = Look {
            yaw: -179.0,
            pitch: 88.0,
        };
        assert_eq!(arrival(Some(Facing::West), from_north).yaw, 90.0);
        assert_eq!(arrival(Some(Facing::West), from_south).yaw, 90.0);
    }

    #[test]
    fn a_ride_keeps_the_horizontal_motion_and_stops_the_vertical() {
        assert_eq!(
            arrival_velocity([0.25, 0.42, -0.18]),
            [0.25, 0.0, -0.18],
            "horizontal kept exactly, vertical zeroed (TeleportPacket.java:88)"
        );
        assert_eq!(
            arrival_velocity([-0.1, -0.0784, 0.0]),
            [-0.1, 0.0, 0.0],
            "a falling arrival's horizontal motion is kept too"
        );
    }

    #[test]
    fn a_still_player_arrives_still() {
        assert_eq!(arrival_velocity([0.0, 0.3332, 0.0]), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn a_non_finite_motion_reads_as_stopped() {
        assert_eq!(
            arrival_velocity([f64::NAN, 1.0, f64::INFINITY]),
            [0.0, 0.0, 0.0],
            "set_velocity refuses a non-finite value wholesale; stop that axis"
        );
        assert_eq!(
            arrival_velocity([0.25, f64::NAN, -0.18]),
            [0.25, 0.0, -0.18],
            "one bad axis does not stop the other"
        );
    }

    #[test]
    fn only_a_directional_elevator_with_the_arrow_shown_draws_one() {
        assert!(arrow_shown(true, true));
        assert!(!arrow_shown(true, false), "a hidden arrow does not draw");
        assert!(
            !arrow_shown(false, true),
            "a plain elevator has no arrow to show"
        );
        assert!(!arrow_shown(false, false));
        assert!(
            arrow_shown(true, SHOW_ARROW_DEFAULT),
            "upstream defaults show_arrow to true"
        );
    }

    #[test]
    fn the_arrow_texture_turns_with_the_facing() {
        assert_eq!(arrow_texture_rotation(Facing::South), 270);
        assert_eq!(arrow_texture_rotation(Facing::West), 0);
        assert_eq!(arrow_texture_rotation(Facing::North), 90);
        assert_eq!(arrow_texture_rotation(Facing::East), 180);
    }

    #[test]
    fn the_arrow_quad_rotates_with_the_facing() {
        assert_eq!(arrow_quad(Facing::South), ([5.0, 10.0], [11.0, 16.0]));
        assert_eq!(arrow_quad(Facing::West), ([10.0, 5.0], [16.0, 11.0]));
        assert_eq!(arrow_quad(Facing::North), ([5.0, 0.0], [11.0, 6.0]));
        assert_eq!(arrow_quad(Facing::East), ([0.0, 5.0], [6.0, 11.0]));
    }

    const PLAIN: ElevatorOptions = ElevatorOptions {
        directional: false,
        show_arrow: true,
        facing: Facing::North,
    };
    const DIRECTIONAL_EAST: ElevatorOptions = ElevatorOptions {
        directional: true,
        show_arrow: true,
        facing: Facing::East,
    };

    #[test]
    fn the_hide_arrow_and_facing_widgets_show_only_on_a_directional_elevator() {
        let widgets = [
            GuiSlot::HideArrow,
            GuiSlot::FacingNorth,
            GuiSlot::FacingEast,
            GuiSlot::FacingSouth,
            GuiSlot::FacingWest,
        ];
        for slot in widgets {
            assert!(
                !gui_slot_visible(slot, PLAIN),
                "{slot:?} is hidden upstream on a plain elevator (ElevatorScreen.java:64-70)"
            );
            assert!(
                gui_slot_visible(slot, DIRECTIONAL_EAST),
                "{slot:?} is shown upstream on a directional elevator"
            );
        }
        assert!(
            gui_slot_visible(GuiSlot::Directional, PLAIN),
            "the directional checkbox is always shown"
        );
        assert!(
            gui_slot_visible(GuiSlot::ResetCamo, PLAIN),
            "the reset-camouflage button is always shown"
        );
    }

    #[test]
    fn the_directional_toggle_flips_only_the_directional_state() {
        let on = gui_click(GuiSlot::Directional, PLAIN).expect("the toggle acts");
        assert!(on.directional);
        assert!(on.show_arrow, "the arrow state is untouched");
        assert_eq!(on.facing, Facing::North);
        let off = gui_click(GuiSlot::Directional, DIRECTIONAL_EAST).expect("the toggle acts");
        assert!(!off.directional);
        assert_eq!(off.facing, Facing::East);
    }

    #[test]
    fn the_hide_arrow_toggle_only_acts_on_a_directional_elevator() {
        let hidden = gui_click(GuiSlot::HideArrow, DIRECTIONAL_EAST).expect("the toggle acts");
        assert!(!hidden.show_arrow, "hide-arrow selects the arrow off");
        assert!(hidden.directional, "the directional state is untouched");
        assert_eq!(
            gui_click(GuiSlot::HideArrow, PLAIN),
            None,
            "upstream hides the widget on a plain elevator"
        );
    }

    #[test]
    fn each_facing_slot_sets_its_facing_absolutely() {
        for (slot, want) in [
            (GuiSlot::FacingNorth, Facing::North),
            (GuiSlot::FacingEast, Facing::East),
            (GuiSlot::FacingSouth, Facing::South),
            (GuiSlot::FacingWest, Facing::West),
        ] {
            let got = gui_click(slot, DIRECTIONAL_EAST).expect("the facing slot acts");
            assert_eq!(got.facing, want, "{slot:?} sets {want:?} from east");
            assert!(got.directional && got.show_arrow, "other states untouched");
            assert_eq!(gui_click(slot, PLAIN), None, "{slot:?} hidden when plain");
            assert_eq!(slot.facing(), Some(want));
        }
        assert_eq!(GuiSlot::Directional.facing(), None);
        assert_eq!(GuiSlot::ResetCamo.facing(), None);
    }

    #[test]
    fn the_reset_camo_slot_never_acts_while_camo_is_blocked() {
        assert_eq!(gui_click(GuiSlot::ResetCamo, DIRECTIONAL_EAST), None);
        assert_eq!(gui_click(GuiSlot::ResetCamo, PLAIN), None);
    }

    #[test]
    fn each_slot_shows_its_current_state_as_an_item() {
        assert_eq!(
            gui_slot_item(GuiSlot::Directional, PLAIN),
            "minecraft:stick"
        );
        assert_eq!(
            gui_slot_item(GuiSlot::Directional, DIRECTIONAL_EAST),
            "minecraft:compass"
        );
        assert_eq!(
            gui_slot_item(GuiSlot::HideArrow, DIRECTIONAL_EAST),
            "minecraft:arrow"
        );
        assert_eq!(
            gui_slot_item(
                GuiSlot::HideArrow,
                ElevatorOptions {
                    show_arrow: false,
                    ..DIRECTIONAL_EAST
                }
            ),
            "minecraft:barrier"
        );
        assert_eq!(
            gui_slot_item(GuiSlot::FacingNorth, DIRECTIONAL_EAST),
            "minecraft:red_dye",
            "a non-current facing slot shows its dye"
        );
        assert_eq!(
            gui_slot_item(GuiSlot::FacingEast, DIRECTIONAL_EAST),
            "minecraft:barrier",
            "the current facing's button is inactive upstream"
        );
        assert_eq!(
            gui_slot_item(
                GuiSlot::FacingNorth,
                ElevatorOptions {
                    facing: Facing::North,
                    ..DIRECTIONAL_EAST
                }
            ),
            "minecraft:barrier"
        );
        assert_eq!(
            gui_slot_item(GuiSlot::ResetCamo, DIRECTIONAL_EAST),
            "minecraft:barrier"
        );
    }

    #[test]
    fn a_ride_charges_exactly_the_cost_when_the_progress_covers_it() {
        assert_eq!(xp_drain(0, 10, 1), Some((0, 9)));
        assert_eq!(xp_drain(0, 10, 10), Some((0, 0)), "exact cover empties");
        assert_eq!(xp_drain(0, 3, XP_COST), Some((0, 2)));
    }

    #[test]
    fn a_ride_without_the_points_and_without_a_level_is_refused() {
        assert_eq!(xp_drain(0, 0, 1), None);
        assert_eq!(
            xp_drain(0, 3, 4),
            None,
            "progress below the cost at level 0 cannot pay"
        );
    }

    #[test]
    fn holding_any_level_always_affords_the_charge() {
        assert_eq!(
            xp_drain(1, 0, 1),
            Some((0, 6)),
            "level 1 with no progress still pays one point, borrowing level 0's 7"
        );
        assert_eq!(
            xp_drain(1, 0, 10),
            Some((0, 0)),
            "the charge clamps at zero as vanilla point removal does"
        );
        assert_eq!(xp_drain(2, 3, 10), Some((1, 2)), "borrows stay exact");
    }

    #[test]
    fn the_needed_points_follow_the_vanilla_curve() {
        assert_eq!(xp_needed(0), 7);
        assert_eq!(xp_needed(14), 35);
        assert_eq!(xp_needed(15), 37);
        assert_eq!(xp_needed(29), 107);
        assert_eq!(xp_needed(30), 112);
        assert_eq!(xp_needed(31), 121);
    }

    #[test]
    fn the_xp_toggle_item_shows_its_state() {
        assert_eq!(use_xp_item(true), "minecraft:experience_bottle");
        assert_eq!(use_xp_item(false), "minecraft:stick");
        assert_eq!(
            use_xp_item(USE_XP_DEFAULT),
            "minecraft:stick",
            "upstream defaults useXP off"
        );
        assert_eq!(XP_COST, 1, "upstream defaults the charge to one point");
    }

    #[test]
    fn the_xp_amount_cycles_1_5_10_and_wraps() {
        assert_eq!(next_xp_amount(1), 5);
        assert_eq!(next_xp_amount(5), 10);
        assert_eq!(next_xp_amount(10), 1, "10 wraps to the default");
        assert_eq!(next_xp_amount(0), 1, "unknown values reset to 1");
        assert_eq!(next_xp_amount(99), 1);
        assert_eq!(XP_AMOUNTS, [1, 5, 10]);
    }

    #[test]
    fn each_xp_amount_shows_its_item() {
        assert_eq!(xp_amount_item(1), "minecraft:iron_nugget");
        assert_eq!(xp_amount_item(5), "minecraft:gold_nugget");
    }

    #[test]
    fn the_config_text_round_trips_the_switches() {
        let custom = Switches {
            use_xp: true,
            xp_amount: 5,
            same_color: false,
            range: 12,
            precision: false,
            activation: 2,
            reset_pitch_normal: true,
            reset_pitch_directional: false,
        };
        assert_eq!(parse_config(&config_text(&custom)), custom);
        assert_eq!(
            parse_config(&config_text(&Switches::default())),
            Switches::default()
        );
        let text = config_text(&custom);
        for needle in [
            "use_xp = true",
            "xp_amount = 5",
            "same_color = false",
            "range = 12",
            "precision = false",
            "activation = 2",
            "reset_pitch_normal = true",
            "reset_pitch_directional = false",
        ] {
            assert!(text.contains(needle), "config text carries {needle}");
        }
    }

    #[test]
    fn the_pitch_switches_level_only_their_own_kind_when_on() {
        // Normal on: pitch levelled, yaw kept. Normal off: pitch kept.
        assert_eq!(
            arrival_with(None, ARRIVING, true, true),
            Look {
                yaw: 33.0,
                pitch: 0.0
            }
        );
        assert_eq!(arrival_with(None, ARRIVING, false, true), ARRIVING);
        // Directional on: yaw turns to facing and pitch levelled.
        assert_eq!(
            arrival_with(Some(Facing::East), ARRIVING, false, true),
            Look {
                yaw: 270.0,
                pitch: 0.0
            }
        );
        // Directional off: yaw still turns, pitch kept exactly.
        assert_eq!(
            arrival_with(Some(Facing::East), ARRIVING, true, false),
            Look {
                yaw: 270.0,
                pitch: 40.0
            }
        );
        // The other switch must not leak across kinds.
        assert_eq!(
            arrival_with(None, ARRIVING, false, false),
            ARRIVING,
            "both off: plain landing unchanged"
        );
        assert_eq!(reset_pitch_item(true), "minecraft:spyglass");
        assert_eq!(reset_pitch_item(false), "minecraft:clock");
    }

    #[test]
    fn missing_or_garbage_config_keeps_the_defaults() {
        assert_eq!(parse_config(""), Switches::default());
        assert_eq!(parse_config("nonsense\nfoo = bar\n"), Switches::default());
        let partial = parse_config("xp_amount = 10\n");
        assert_eq!(partial.xp_amount, 10, "partial text");
        assert!(!partial.use_xp && partial.same_color && partial.precision);
        assert!(parse_config("use_xp = true\n").use_xp);
        assert_eq!(
            parse_config("use_xp = true\nxp_amount = 7\nrange = 99\nactivation = 42\n"),
            Switches {
                use_xp: true,
                ..Switches::default()
            },
            "out-of-cycle values reset to their defaults"
        );
        assert_eq!(
            parse_config("  use_xp=true  \n xp_amount = 5 \n"),
            Switches {
                use_xp: true,
                xp_amount: 5,
                ..Switches::default()
            },
            "whitespace around keys and values is tolerated"
        );
    }

    #[test]
    fn the_range_and_activation_cycles_wrap_and_reset() {
        assert_eq!(next_range(384), 3);
        assert_eq!(next_range(3), 12);
        assert_eq!(next_range(12), 384);
        assert_eq!(next_range(99), 384);
        assert_eq!(next_activation(6), 1);
        assert_eq!(next_activation(1), 2);
        assert_eq!(next_activation(2), 6);
        assert_eq!(next_activation(0), 6);
        assert_eq!(RANGE_VALUES, [3, 12, 384]);
        assert_eq!(ACTIVATION_VALUES, [1, 2, 6]);
    }

    #[test]
    fn each_value_slot_shows_its_item() {
        assert_eq!(range_item(3), "minecraft:flint");
        assert_eq!(range_item(12), "minecraft:iron_ingot");
        assert_eq!(range_item(384), "minecraft:ender_pearl");
        assert_eq!(
            range_item(99),
            "minecraft:ender_pearl",
            "unknown shows the default"
        );
        assert_eq!(activation_item(1), "minecraft:tripwire_hook");
        assert_eq!(activation_item(2), "minecraft:lantern");
        assert_eq!(activation_item(6), "minecraft:beacon");
        assert_eq!(
            activation_item(9),
            "minecraft:beacon",
            "unknown shows the default"
        );
        assert_eq!(same_color_item(true), "minecraft:lime_dye");
        assert_eq!(same_color_item(false), "minecraft:gray_dye");
        assert_eq!(precision_item(true), "minecraft:spyglass");
        assert_eq!(precision_item(false), "minecraft:clock");
    }

    #[test]
    fn the_ride_gates_are_inclusive_at_their_bounds() {
        assert!(within_range(63, 66, 3), "distance == range rides");
        assert!(!within_range(63, 69, 3));
        assert!(within_range(69, 63, 12));
        assert!(activation_allows(0, 1));
        assert!(!activation_allows(1, 1));
        assert!(activation_allows(3, 6));
        assert!(!activation_allows(3, 2));
        assert!(!activation_allows(3, 1));
        assert_eq!(xp_amount_item(10), "minecraft:emerald");
        assert_eq!(
            xp_amount_item(7),
            "minecraft:iron_nugget",
            "unknown shows the default"
        );
    }

    #[test]
    fn the_state_spellings_are_the_four_facings() {
        assert_eq!(Facing::parse("north"), Some(Facing::North));
        assert_eq!(Facing::parse("south"), Some(Facing::South));
        assert_eq!(Facing::parse("west"), Some(Facing::West));
        assert_eq!(Facing::parse("east"), Some(Facing::East));
        assert_eq!(
            Facing::parse("up"),
            None,
            "a vertical facing is not readable"
        );
        assert_eq!(Facing::parse(""), None);
    }

    const FULL: [[f64; 6]; 1] = [[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]];

    #[test]
    fn a_full_box_covers_the_cell_and_a_slab_does_not() {
        assert!(covers_the_cell(&FULL));
        assert!(!covers_the_cell(&[[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]));
        assert!(!covers_the_cell(&[]), "no boxes cover nothing");
    }

    #[test]
    fn two_halves_cover_the_cell_even_though_neither_half_does() {
        let halves = [
            [0.0, 0.0, 0.0, 1.0, 0.5, 1.0],
            [0.0, 0.5, 0.0, 1.0, 1.0, 1.0],
        ];
        assert!(covers_the_cell(&halves), "the union is the cube, no box is");
    }

    #[test]
    fn boxes_with_a_corner_gap_do_not_cover_the_cell() {
        let notched = [
            [0.0, 0.0, 0.0, 1.0, 0.5, 1.0],
            [0.0, 0.5, 0.0, 0.5, 1.0, 1.0],
        ];
        assert!(
            !covers_the_cell(&notched),
            "the bounds span the cube but the union has a hole"
        );
    }

    #[test]
    fn glass_and_leaves_never_suffocate_however_full() {
        for name in [
            "minecraft:glass",
            "minecraft:red_stained_glass",
            "minecraft:oak_leaves",
            "minecraft:waxed_copper_grate",
        ] {
            assert!(!suffocates(name, true, false, &FULL), "{name} suffocated");
        }
    }

    #[test]
    fn farmland_suffocates_although_its_shape_is_short() {
        let farmland = [[0.0, 0.0, 0.0, 1.0, 0.9375, 1.0]];
        assert!(suffocates("minecraft:farmland", false, false, &farmland));
    }

    #[test]
    fn a_tagged_covering_block_suffocates_and_an_untagged_one_does_not() {
        assert!(suffocates("minecraft:stone", true, false, &FULL));
        assert!(!suffocates("minecraft:chorus_flower", false, false, &FULL));
    }

    #[test]
    fn an_extended_piston_does_not_suffocate() {
        assert!(suffocates("minecraft:piston", true, false, &FULL));
        assert!(!suffocates("minecraft:piston", true, true, &FULL));
    }
}
