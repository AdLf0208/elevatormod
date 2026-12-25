//! The camouflage rules: what a click with a block item does on an elevator,
//! and how the published outline/collision boxes are written for the harness.
//!
//! Pure rules only (no `mod_api` types): the glue in [`crate::support`] reads
//! the level and the block entity, this module decides and formats.

/// The block-entity saved-data key an adopted camouflage state is stored under
/// (upstream keeps the same idea in its block entity's `held_id`).
pub const CAMO_KEY: &str = "Camo";

/// What a right click on an elevator does with its camouflage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CamoAction {
    /// Adopt the clicked block item's placement state as the camouflage.
    Adopt,
    /// Open the elevator's options menu.
    Menu,
}

/// Decide a click: a valid held block adopts, anything else opens the menu
/// (upstream's `useItemOn` order).
pub fn decide(adoptable: bool) -> CamoAction {
    if adoptable {
        CamoAction::Adopt
    } else {
        CamoAction::Menu
    }
}

/// Whether a state may be adopted as camouflage: not air, not an elevator, a
/// non-empty collision and something drawn (the pin's stand-in for upstream's
/// `RenderShape.MODEL` check).
pub fn adoptable(block_id: &str, collision_empty: bool, visual_empty: bool) -> bool {
    block_id != "minecraft:air"
        && !block_id.starts_with("elevatorid:")
        && !collision_empty
        && !visual_empty
}

/// The boxes as `[[min_x,min_y,min_z,max_x,max_y,max_z],…]`, each coordinate
/// in its shortest exact decimal form (`0`, `0.5`, `1`).
pub fn boxes_text(boxes: &[[f64; 6]]) -> String {
    let listed: Vec<String> = boxes
        .iter()
        .map(|b| format!("[{},{},{},{},{},{}]", b[0], b[1], b[2], b[3], b[4], b[5]))
        .collect();
    format!("[{}]", listed.join(","))
}

/// The harness readout of an elevator at `pos`:
/// `elevatorid shape <x> <y> <z> = collision <boxes> outline <boxes> outline_count <n>`.
pub fn shape_line(pos: [i32; 3], collision: &[[f64; 6]], outline: &[[f64; 6]]) -> String {
    format!(
        "elevatorid shape {} {} {} = collision {} outline {} outline_count {}",
        pos[0],
        pos[1],
        pos[2],
        boxes_text(collision),
        boxes_text(outline),
        outline.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_held_block_adopts() {
        assert_eq!(decide(true), CamoAction::Adopt);
    }

    #[test]
    fn a_click_without_a_valid_block_opens_the_menu() {
        assert_eq!(decide(false), CamoAction::Menu);
    }

    #[test]
    fn air_elevators_and_empty_shapes_are_not_adoptable() {
        assert!(adoptable("minecraft:stone", false, false));
        assert!(!adoptable("minecraft:air", false, false));
        assert!(!adoptable("elevatorid:elevator_white", false, false));
        assert!(!adoptable("minecraft:stone", true, false), "no collision");
        assert!(!adoptable("minecraft:stone", false, true), "nothing drawn");
    }

    #[test]
    fn boxes_are_written_in_the_harness_form() {
        assert_eq!(boxes_text(&[]), "[]");
        assert_eq!(
            boxes_text(&[[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]),
            "[[0,0,0,1,0.5,1]]"
        );
    }

    #[test]
    fn the_shape_line_names_both_lists_and_the_outline_count() {
        let line = shape_line(
            [40, 64, 0],
            &[[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]],
            &[[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]],
        );
        assert_eq!(
            line,
            "elevatorid shape 40 64 0 = collision [[0,0,0,1,0.5,1]] outline [[0,0,0,1,0.5,1]] outline_count 1"
        );
    }
}
