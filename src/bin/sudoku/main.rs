//! # Coding Challenges - Sudoku
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-sudoku>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge

mod colors;

use macroquad::prelude::*;

const BORDER_SM_THICKNESS: f32 = 1.0;
const BORDER_LG_THICKNESS: f32 = 3.0;
const CELL_SIDE_LENGTH: f32 = 60.0;
const MARGIN: f32 = 40.0;

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(colors::BG);

        #[allow(clippy::cast_precision_loss)]
        for i in 0..10 {
            draw_line(
                MARGIN,
                MARGIN + (i as f32) * CELL_SIDE_LENGTH,
                MARGIN + CELL_SIDE_LENGTH * 9.0,
                MARGIN + (i as f32) * CELL_SIDE_LENGTH,
                BORDER_SM_THICKNESS,
                colors::BORDER_SM,
            );
        }

        #[allow(clippy::cast_precision_loss)]
        for i in 0..10 {
            draw_line(
                MARGIN + (i as f32) * CELL_SIDE_LENGTH,
                MARGIN,
                MARGIN + (i as f32) * CELL_SIDE_LENGTH,
                MARGIN + CELL_SIDE_LENGTH * 9.0,
                BORDER_SM_THICKNESS,
                colors::BORDER_SM,
            );
        }

        #[allow(clippy::cast_precision_loss)]
        for i in 0..4 {
            draw_line(
                MARGIN + (i as f32) * CELL_SIDE_LENGTH * 3.0,
                MARGIN,
                MARGIN + (i as f32) * CELL_SIDE_LENGTH * 3.0,
                MARGIN + CELL_SIDE_LENGTH * 9.0,
                BORDER_LG_THICKNESS,
                colors::BORDER_LG,
            );
        }

        #[allow(clippy::cast_precision_loss)]
        for i in 0..4 {
            draw_line(
                MARGIN,
                MARGIN + (i as f32) * CELL_SIDE_LENGTH * 3.0,
                MARGIN + CELL_SIDE_LENGTH * 9.0,
                MARGIN + (i as f32) * CELL_SIDE_LENGTH * 3.0,
                BORDER_LG_THICKNESS,
                colors::BORDER_LG,
            );
        }

        next_frame().await;
    }
}

fn window_conf() -> Conf {
    #[allow(clippy::cast_possible_truncation)]
    Conf {
        window_title: String::from("Sudoku"),
        window_width: (2.0 * MARGIN + 9.0 * CELL_SIDE_LENGTH) as i32,
        window_height: (2.0 * MARGIN + 9.0 * CELL_SIDE_LENGTH) as i32,
        window_resizable: false,
        ..Default::default()
    }
}
