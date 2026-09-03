use macroquad::{shapes::draw_line, text::draw_text};

use crate::{
    colors,
    consts::{
        BORDER_LG_THICKNESS, BORDER_SM_THICKNESS, CELL_SIDE_LENGTH, MARGIN, NUMBER_ROW_HEIGHT,
    },
};

pub fn draw_number_row() {
    #[allow(clippy::cast_precision_loss)]
    for i in 1..=9 {
        draw_text(
            i.to_string(),
            MARGIN + CELL_SIDE_LENGTH * (i as f32) - CELL_SIDE_LENGTH / 2.0 - 10.0,
            MARGIN + CELL_SIDE_LENGTH * 9.0 + NUMBER_ROW_HEIGHT / 2.0,
            40.0,
            colors::BORDER_LG,
        );
    }
}

pub fn draw_grid() {
    draw_small_grid();
    draw_large_grid();
}

fn draw_small_grid() {
    #[allow(clippy::cast_precision_loss)]
    for i in 0..=9 {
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
    for i in 0..=9 {
        draw_line(
            MARGIN + (i as f32) * CELL_SIDE_LENGTH,
            MARGIN,
            MARGIN + (i as f32) * CELL_SIDE_LENGTH,
            MARGIN + CELL_SIDE_LENGTH * 9.0,
            BORDER_SM_THICKNESS,
            colors::BORDER_SM,
        );
    }
}
fn draw_large_grid() {
    #[allow(clippy::cast_precision_loss)]
    for i in 0..=3 {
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
    for i in 0..=3 {
        draw_line(
            MARGIN,
            MARGIN + (i as f32) * CELL_SIDE_LENGTH * 3.0,
            MARGIN + CELL_SIDE_LENGTH * 9.0,
            MARGIN + (i as f32) * CELL_SIDE_LENGTH * 3.0,
            BORDER_LG_THICKNESS,
            colors::BORDER_LG,
        );
    }
}
