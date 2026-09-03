//! # Coding Challenges - Sudoku
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-sudoku>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge

mod colors;
mod consts;
mod ui;

use macroquad::prelude::*;

use crate::consts::{CELL_SIDE_LENGTH, MARGIN, NUMBER_ROW_HEIGHT};

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(colors::BG);
        ui::draw_grid();
        ui::draw_number_row();

        if is_mouse_button_pressed(MouseButton::Left) {
            println!("pressed at {}, {}", mouse_position().0, mouse_position().1);
        }

        next_frame().await;
    }
}

fn window_conf() -> Conf {
    #[allow(clippy::cast_possible_truncation)]
    Conf {
        window_title: String::from("Sudoku"),
        window_width: (2.0 * MARGIN + 9.0 * CELL_SIDE_LENGTH) as i32,
        window_height: (MARGIN + 9.0 * CELL_SIDE_LENGTH + NUMBER_ROW_HEIGHT) as i32,
        window_resizable: false,
        ..Default::default()
    }
}
