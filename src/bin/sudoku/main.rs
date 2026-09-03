//! # Coding Challenges - Sudoku
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-sudoku>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge

mod colors;
mod events;
mod ui;

use macroquad::prelude::*;

use crate::events::{ClickEvent, HoverEvent};

#[macroquad::main(window_conf)]
async fn main() {
    let mut selected_num = 4;
    let mut highlighted_num = None;

    loop {
        clear_background(colors::BG);
        ui::draw_grid();
        ui::draw_number_row(selected_num, highlighted_num);

        let (x, y) = mouse_position();

        if is_mouse_button_pressed(MouseButton::Left) {
            match ClickEvent::from_coords(x, y) {
                None => {}
                Some(ClickEvent::SelectNum(num)) => selected_num = num,
            }
        }

        match HoverEvent::from_coords(x, y) {
            None => highlighted_num = None,
            Some(HoverEvent::HighlightNum(num)) => highlighted_num = Some(num),
        }

        next_frame().await;
    }
}

fn window_conf() -> Conf {
    #[allow(clippy::cast_possible_truncation)]
    Conf {
        window_title: String::from("Sudoku"),
        window_width: (ui::x_cell_start(9) + ui::margin()) as i32,
        window_height: (ui::y_num_row_end() + ui::num_row_margin()) as i32,
        window_resizable: false,
        ..Default::default()
    }
}
