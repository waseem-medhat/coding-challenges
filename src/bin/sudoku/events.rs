use crate::ui;

pub enum ClickEvent {
    SelectNum(u8),
    FillCell(u8, u8),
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

        // fill cell
        for row_idx in 0..9 {
            #[allow(clippy::cast_sign_loss)]
            if (ui::y_cell_start(row_idx)..ui::y_cell_start(row_idx + 1)).contains(&y) {
                for col_idx in 0..9 {
                    if (ui::x_cell_start(col_idx)..ui::x_cell_start(col_idx + 1)).contains(&x) {
                        let selected_row = num_row_index_from_x_coord(y);
                        let selected_col = num_row_index_from_x_coord(x);
                        return Some(Self::FillCell(selected_row as u8, selected_col as u8));
                    }
                }
            }
        }

        None
    }
}

pub enum HoverEvent {
    HighlightNum(u8),
    HighlightCell(u8, u8),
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

        // highlight cell
        for row_idx in 0..9 {
            #[allow(clippy::cast_sign_loss)]
            if (ui::y_cell_start(row_idx)..ui::y_cell_start(row_idx + 1)).contains(&y) {
                for col_idx in 0..9 {
                    if (ui::x_cell_start(col_idx)..ui::x_cell_start(col_idx + 1)).contains(&x) {
                        let selected_row = num_row_index_from_x_coord(y);
                        let selected_col = num_row_index_from_x_coord(x);
                        return Some(Self::HighlightCell(selected_row as u8, selected_col as u8));
                    }
                }
            }
        }

        None
    }
}

#[allow(clippy::cast_possible_truncation)]
fn num_row_index_from_x_coord(x: f32) -> i8 {
    ((x - ui::margin()) / ui::cell_side_length()).floor() as i8
}
