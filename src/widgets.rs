//! The options menu's widget set: the button grid the screen draws beside the
//! item slots, the button ids a press sends to the server and the labels the
//! screen shows.
//!
//! Pure rules only (no `mod_api` types): the glue in [`crate::support`] draws
//! and dispatches, this module decides where each widget is, what a press at a
//! point hits and which ids the menu accepts.

/// The widget buttons the options screen draws.
pub const WIDGETS: usize = 8;

/// The widget that only counts presses (the parsed counter of the e2e).
pub const PRESS: usize = 7;

/// The grid's top-left in GUI pixels from the screen's top left: under the
/// two item-slot rows and the player inventory.
pub const ORIGIN: [f32; 2] = [8.0, 170.0];

/// One widget's size in GUI pixels.
pub const CELL: [f32; 2] = [40.0, 18.0];

/// The distance between two widgets' top-left corners.
pub const STRIDE: [f32; 2] = [42.0, 20.0];

/// Widgets per row.
pub const COLUMNS: usize = 4;

/// The static labels, in widget order; [`PRESS`]'s is the live counter.
const LABELS: [&str; 7] = [
    "Directional",
    "Hide Arrow",
    "North",
    "East",
    "South",
    "West",
    "Reset Camo",
];

/// The rectangle of widget `index`: `[x, y, width, height]` in GUI pixels
/// from the screen's top left.
pub fn widget_rect(index: usize) -> [f32; 4] {
    debug_assert!(index < WIDGETS, "widget {index} is past the grid");
    let column = (index % COLUMNS) as f32;
    let row = (index / COLUMNS) as f32;
    [
        ORIGIN[0] + column * STRIDE[0],
        ORIGIN[1] + row * STRIDE[1],
        CELL[0],
        CELL[1],
    ]
}

/// The button id (widget index + 1) a press at `at` sends, or none: half-open
/// rectangles, so a press on a widget's right or bottom edge belongs to the
/// next one (or to nothing).
pub fn button_at(at: [f32; 2]) -> Option<i32> {
    (0..WIDGETS).find_map(|index| {
        let [x, y, w, h] = widget_rect(index);
        let inside = at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h;
        inside.then_some(index as i32 + 1)
    })
}

/// Whether the menu accepts button `id`: exactly the ids [`button_at`] sends.
pub fn valid_button(id: i32) -> bool {
    (1..=WIDGETS as i32).contains(&id)
}

/// The label drawn on widget `index`, the press counter filled in.
pub fn label(index: usize, button: u32, click: u32) -> String {
    if index == PRESS {
        return press_label(button, click);
    }
    LABELS.get(index).copied().unwrap_or("?").to_owned()
}

/// The press widget's label: both counters, as the e2e parses them back.
pub fn press_label(button: u32, click: u32) -> String {
    format!("Press {button}/{click}")
}

/// The `/elevatorid widget` readout of the counters saved at `pos`.
pub fn counter_line(pos: [i32; 3], button: i32, click: i32) -> String {
    format!(
        "elevatorid widget {} {} {} = button {button} click {click}",
        pos[0], pos[1], pos[2]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_widget_grid_places_eight_buttons_in_two_rows() {
        assert_eq!(widget_rect(0), [8.0, 170.0, 40.0, 18.0]);
        assert_eq!(widget_rect(3), [134.0, 170.0, 40.0, 18.0]);
        assert_eq!(widget_rect(4), [8.0, 190.0, 40.0, 18.0]);
        assert_eq!(widget_rect(7), [134.0, 190.0, 40.0, 18.0]);
    }

    #[test]
    fn a_press_hits_the_widget_under_it_and_the_gaps_belong_to_none() {
        assert_eq!(button_at([10.0, 172.0]), Some(1));
        assert_eq!(button_at([135.0, 192.0]), Some(8));
        assert_eq!(button_at([48.0, 175.0]), None, "the gap between columns");
        assert_eq!(button_at([10.0, 189.0]), None, "the gap between rows");
        assert_eq!(button_at([180.0, 200.0]), None, "past the grid");
        assert_eq!(button_at([7.0, 175.0]), None, "left of the grid");
    }

    #[test]
    fn only_the_eight_button_ids_are_valid() {
        assert!(valid_button(1));
        assert!(valid_button(8));
        assert!(!valid_button(0));
        assert!(!valid_button(9));
        assert!(!valid_button(-3));
    }

    #[test]
    fn every_widget_has_its_label_and_the_press_one_counts() {
        for index in 0..WIDGETS - 1 {
            assert!(!label(index, 0, 0).is_empty(), "widget {index}");
        }
        assert_eq!(label(0, 0, 0), "Directional");
        assert_eq!(label(6, 0, 0), "Reset Camo");
        assert_eq!(label(PRESS, 2, 3), "Press 2/3");
        let mut seen = std::collections::BTreeSet::new();
        for index in 0..WIDGETS - 1 {
            assert!(
                seen.insert(label(index, 0, 0)),
                "widget {index} repeats a label"
            );
        }
    }

    #[test]
    fn the_press_label_carries_both_counters() {
        assert_eq!(press_label(0, 0), "Press 0/0");
        assert_eq!(press_label(1, 1), "Press 1/1");
        assert_eq!(press_label(12, 9), "Press 12/9");
    }

    #[test]
    fn the_counter_line_names_the_position_and_both_counts() {
        assert_eq!(
            counter_line([10, 66, -6], 1, 2),
            "elevatorid widget 10 66 -6 = button 1 click 2"
        );
    }
}
