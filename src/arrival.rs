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
/// One elevator's options, as its GUI shows them: the three block states the
/// options screen writes (upstream's checkboxes and facing controller).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElevatorOptions {
    pub directional: bool,
    pub show_arrow: bool,
    pub facing: Facing,
}

/// One menu slot of the options GUI, in slot order (upstream widget order:
/// directional toggle, hide-arrow toggle, facing controller, reset camouflage).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSlot {
    Directional,
    HideArrow,
    FacingCycle,
    ResetCamo,
}

/// What a click on `slot` does to `options`: the new options, or None for a
/// slot that cannot act (the hide-arrow and facing widgets exist only on a
/// directional elevator upstream, and reset-camouflage is blocked with camo).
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
        GuiSlot::FacingCycle if options.directional => {
            let order = [Facing::North, Facing::East, Facing::South, Facing::West];
            let next = order
                .iter()
                .position(|facing| *facing == options.facing)
                .map(|index| order[(index + 1) % order.len()])?;
            Some(ElevatorOptions {
                facing: next,
                ..options
            })
        }
        GuiSlot::HideArrow | GuiSlot::FacingCycle | GuiSlot::ResetCamo => None,
    }
}

/// The item id each slot shows for `options` (the chest-menu encoding of the
/// upstream checkboxes: compass/stick for directional, arrow/barrier for the
/// arrow's visibility, a dye per facing, barrier for the inert reset slot).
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
        GuiSlot::FacingCycle => match options.facing {
            Facing::North => "minecraft:red_dye",
            Facing::East => "minecraft:yellow_dye",
            Facing::South => "minecraft:green_dye",
            Facing::West => "minecraft:blue_dye",
        },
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
    let (yaw, reset_pitch) = match facing {
        Some(facing) => (facing.yaw(), RESET_PITCH_DIRECTIONAL),
        None => (current.yaw, RESET_PITCH_NORMAL),
    };
    Look {
        yaw,
        pitch: if reset_pitch { 0.0 } else { current.pitch },
    }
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
    fn the_facing_slot_cycles_by_yaw_on_a_directional_elevator() {
        let east = gui_click(GuiSlot::FacingCycle, DIRECTIONAL_EAST).expect("the cycle acts");
        assert_eq!(east.facing, Facing::South, "east cycles to south");
        let north = ElevatorOptions {
            facing: Facing::North,
            ..DIRECTIONAL_EAST
        };
        assert_eq!(
            gui_click(GuiSlot::FacingCycle, north)
                .expect("the cycle acts")
                .facing,
            Facing::East,
            "north cycles to east"
        );
        assert_eq!(
            gui_click(GuiSlot::FacingCycle, PLAIN),
            None,
            "the facing controller is hidden on a plain elevator"
        );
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
            gui_slot_item(
                GuiSlot::FacingCycle,
                ElevatorOptions {
                    facing: Facing::North,
                    ..DIRECTIONAL_EAST
                }
            ),
            "minecraft:red_dye"
        );
        assert_eq!(
            gui_slot_item(GuiSlot::ResetCamo, DIRECTIONAL_EAST),
            "minecraft:barrier"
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
}
