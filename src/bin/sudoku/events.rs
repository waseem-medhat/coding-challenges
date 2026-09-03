use crate::ui;

pub enum ClickEvent {
    SelectNum(u8),
}

impl ClickEvent {
    pub fn from_coords(x: f32, y: f32) -> Option<Self> {
        // select from num row
        if (ui::y_num_row_start()..ui::y_num_row_end()).contains(&y) {
            let selected_index = num_row_index_from_x_coord(x);

            #[allow(clippy::cast_sign_loss)]
            if (0i8..9).contains(&selected_index) {
                return Some(Self::SelectNum(selected_index as u8 + 1));
            }
        }

        None
    }
}

pub enum HoverEvent {
    HighlightNum(u8),
}

impl HoverEvent {
    pub fn from_coords(x: f32, y: f32) -> Option<Self> {
        // highlight in num row
        if (ui::y_num_row_start()..ui::y_num_row_end()).contains(&y) {
            let selected_index = num_row_index_from_x_coord(x);

            #[allow(clippy::cast_sign_loss)]
            if (0i8..9).contains(&selected_index) {
                return Some(Self::HighlightNum(selected_index as u8 + 1));
            }
        }

        None
    }
}

#[allow(clippy::cast_possible_truncation)]
fn num_row_index_from_x_coord(x: f32) -> i8 {
    ((x - ui::margin()) / ui::cell_side_length()).floor() as i8
}
