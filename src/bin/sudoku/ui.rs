use macroquad::{
    shapes::{draw_line, draw_rectangle},
    text::draw_text,
};

const MARGIN: f32 = 40.0;
const BORDER_SM_THICKNESS: f32 = 1.0;
const BORDER_LG_THICKNESS: f32 = 3.0;
const CELL_SIDE_LENGTH: f32 = 60.0;
const NUM_ROW_MARGIN: f32 = 20.0;

use crate::{colors, ui};

pub fn draw_number_row(selected_number: u8, highlighted_number: Option<u8>) {
    if let Some(num) = highlighted_number {
        draw_rectangle(
            ui::x_cell_start(num - 1),
            ui::y_num_row_start(),
            CELL_SIDE_LENGTH,
            CELL_SIDE_LENGTH,
            colors::HIGHLIGHT,
        );
    }

    for i in 1..=9 {
        draw_text(
            i.to_string(),
            x_cell_start(i) - CELL_SIDE_LENGTH / 2.0 - 10.0,
            y_num_row_start() + CELL_SIDE_LENGTH / 2.0 + 10.0,
            40.0,
            if i == selected_number {
                colors::SELECTED_NUM
            } else {
                colors::DESELECTED_NUM
            },
        );
    }
}

pub fn draw_grid() {
    draw_small_grid();
    draw_large_grid();
}

fn draw_small_grid() {
    for i in 0..=9 {
        draw_line(
            x_cell_start(0),
            y_cell_start(i),
            x_cell_start(9),
            y_cell_start(i),
            BORDER_SM_THICKNESS,
            colors::BORDER_SM,
        );
    }

    for i in 0u8..=9 {
        draw_line(
            y_cell_start(i),
            x_cell_start(0),
            y_cell_start(i),
            x_cell_start(9),
            BORDER_SM_THICKNESS,
            colors::BORDER_SM,
        );
    }
}

fn draw_large_grid() {
    for i in 0..=3 {
        draw_line(
            y_cell_start(0),
            x_cell_start(i * 3),
            y_cell_start(9),
            x_cell_start(i * 3),
            BORDER_LG_THICKNESS,
            colors::BORDER_LG,
        );
    }

    for i in 0..=3 {
        draw_line(
            x_cell_start(i * 3),
            y_cell_start(0),
            x_cell_start(i * 3),
            y_cell_start(9),
            BORDER_LG_THICKNESS,
            colors::BORDER_LG,
        );
    }
}

pub fn draw_highlight(coord: Option<(u8, u8)>) {
    if let Some((x, y)) = coord {
        draw_rectangle(
            ui::x_cell_start(y),
            ui::y_cell_start(x),
            CELL_SIDE_LENGTH,
            CELL_SIDE_LENGTH,
            colors::HIGHLIGHT,
        );
    }
}

pub fn draw_numbers(board: [[u8; 9]; 9]) {
    for row_idx in 0u8..9 {
        for col_idx in 0u8..9 {
            let num = board[row_idx as usize][col_idx as usize];
            if num > 0 {
                draw_text(
                    num.to_string(),
                    x_cell_start(col_idx + 1) - CELL_SIDE_LENGTH / 2.0 - 10.0,
                    y_cell_start(row_idx) + CELL_SIDE_LENGTH / 2.0 + 10.0,
                    40.0,
                    colors::SELECTED_NUM,
                );
            }
        }
    }
}

pub fn margin() -> f32 {
    MARGIN
}

pub fn num_row_margin() -> f32 {
    NUM_ROW_MARGIN
}

pub fn cell_side_length() -> f32 {
    CELL_SIDE_LENGTH
}

pub fn x_cell_start(cell_index: u8) -> f32 {
    MARGIN + CELL_SIDE_LENGTH * f32::from(cell_index)
}

pub fn y_cell_start(cell_index: u8) -> f32 {
    MARGIN + CELL_SIDE_LENGTH * f32::from(cell_index)
}

pub fn y_num_row_start() -> f32 {
    y_cell_start(9) + NUM_ROW_MARGIN + 1.0
}

pub fn y_num_row_end() -> f32 {
    y_num_row_start() + CELL_SIDE_LENGTH
}
