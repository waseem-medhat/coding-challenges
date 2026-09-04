//! # Coding Challenges - Sudoku
//!
//! - Challenge: <https://codingchallenges.fyi/challenges/challenge-sudoku>
//! - Status: **in progress**
//! - TODO
//!   - Complete challenge

mod colors;
mod events;
mod state;
mod ui;
mod validation;

use macroquad::prelude::*;

use crate::{
    events::{ClickEvent, HoverEvent},
    state::State,
};

#[macroquad::main(window_conf)]
async fn main() {
    let mut state = State::new();

    loop {
        clear_background(colors::BG);
        ui::draw_grid();
        ui::draw_highlight(state.highlighted_cell);
        ui::draw_numbers(state.board);
        ui::draw_number_row(state.selected_num, state.highlighted_num);

        let (x, y) = mouse_position();

        if is_mouse_button_pressed(MouseButton::Left) {
            match ClickEvent::from_coords(x, y) {
                None => {}
                Some(ClickEvent::SelectNum(num)) => state.selected_num = num,
                Some(ClickEvent::FillCell(x, y)) => {
                    let current_num = state.board[x as usize][y as usize];
                    state.board[x as usize][y as usize] = if current_num == state.selected_num {
                        0
                    } else {
                        state.selected_num
                    };
                }
            }
        }

        match HoverEvent::from_coords(x, y) {
            Some(HoverEvent::HighlightNum(num)) => state.highlighted_num = Some(num),
            Some(HoverEvent::HighlightCell(x, y)) => state.highlighted_cell = Some((x, y)),
            None => {
                state.highlighted_num = None;
                state.highlighted_cell = None;
            }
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
