use macroquad::prelude::*;

macro_rules! color {
    ($hex:literal) => {{
        const VALUE: Color = $crate::utils::parse_hex_color($hex);
        VALUE
    }};
}

pub(crate) use color;

use crate::GAME_WIDTH;

pub(crate) const fn parse_hex_color(hex: &str) -> Color {
    let bytes = hex.as_bytes();

    let (r, g, b) = match bytes.len() {
        3 => (
            hex_digit(bytes[0]) * 17,
            hex_digit(bytes[1]) * 17,
            hex_digit(bytes[2]) * 17,
        ),
        4 if bytes[0] == b'#' => (
            hex_digit(bytes[1]) * 17,
            hex_digit(bytes[2]) * 17,
            hex_digit(bytes[3]) * 17,
        ),
        6 => (
            hex_digit(bytes[0]) * 16 + hex_digit(bytes[1]),
            hex_digit(bytes[2]) * 16 + hex_digit(bytes[3]),
            hex_digit(bytes[4]) * 16 + hex_digit(bytes[5]),
        ),
        7 if bytes[0] == b'#' => (
            hex_digit(bytes[1]) * 16 + hex_digit(bytes[2]),
            hex_digit(bytes[3]) * 16 + hex_digit(bytes[4]),
            hex_digit(bytes[5]) * 16 + hex_digit(bytes[6]),
        ),
        _ => panic!("Expected #RGB, RGB, #RRGGBB or RRGGBB"),
    };

    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

const fn hex_digit(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => panic!("Invalid hex digit"),
    }
}

pub fn draw_centered(text: &str, y: f32, size: u16, color: Color) {
    draw_centered_at(text, (GAME_WIDTH / 2) as f32, y, size, color);
}

pub fn draw_centered_at(text: &str, x: f32, y: f32, size: u16, color: Color) {
    let width = measure_text(text, None, size, 1.0).width;
    let x = (x - width / 2.0).floor();

    draw_text(text, x, y, size as f32, color);
}
