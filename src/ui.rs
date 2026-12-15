#![allow(dead_code)]

use crate::eadk::{
    display::{self, LCD_WIDTH},
    Color,
};

include!(concat!(env!("OUT_DIR"), "/ui_fonts.rs"));

pub const COL_BACKGROUND: Color = Color::rgb565(23, 23, 23);
pub const COL_SURFACE: Color = Color::rgb565(38, 38, 38);
pub const COL_TRACK: Color = Color::rgb565(64, 64, 64);
pub const COL_TEXT: Color = Color::rgb565(245, 245, 245);
pub const COL_SECONDARY: Color = Color::rgb565(163, 163, 163);
pub const COL_ACCENT: Color = Color::rgb565(56, 189, 248);
pub const COL_RED: Color = Color::rgb565(244, 63, 94);
pub const COL_GREEN: Color = Color::rgb565(5, 150, 105);

pub fn fill_rounded_rect(x: i32, y: i32, w: i32, h: i32, color: Color, background: Color) {
    const INSET: [i32; 12] = [8, 6, 5, 4, 3, 3, 2, 2, 1, 1, 0, 0];
    display::fill_rect(x, y, w, h, color);
    for (row, &pad) in INSET.iter().enumerate() {
        if pad == 0 {
            continue;
        }
        let r = row as i32;
        display::fill_rect(x, y + r, pad, 1, background);
        display::fill_rect(x + w - pad, y + r, pad, 1, background);
        display::fill_rect(x, y + h - 1 - r, pad, 1, background);
        display::fill_rect(x + w - pad, y + h - 1 - r, pad, 1, background);
    }
}

#[inline(never)]
pub fn draw_text(
    x: i32,
    y: i32,
    text: &[u8],
    font_index: usize,
    foreground: Color,
    background: Color,
) {
    if text.last() != Some(&0) {
        return;
    }
    display::draw_string(
        text.as_ptr(),
        x as u16,
        y as u16,
        font_index == UI_FONT_TITLE,
        foreground,
        background,
    );
}

pub fn draw_header(title: &[u8], tag: &[u8]) {
    display::clear(COL_BACKGROUND);
    draw_text(12, 6, title, UI_FONT_SMALL, COL_ACCENT, COL_BACKGROUND);
    draw_text(264, 6, tag, UI_FONT_SMALL, COL_SECONDARY, COL_BACKGROUND);
    display::fill_rect(12, 28, LCD_WIDTH - 24, 1, COL_TRACK);
}

pub fn draw_card() {
    fill_rounded_rect(12, 40, 296, 166, COL_SURFACE, COL_BACKGROUND);
}

pub fn show_error(title: &[u8], line1: &[u8], line2: &[u8]) {
    draw_card();
    fill_rounded_rect(28, 56, 28, 28, COL_RED, COL_SURFACE);
    draw_text(37, 59, b"!\0", UI_FONT_TITLE, COL_TEXT, COL_RED);
    draw_text(68, 61, title, UI_FONT_TITLE, COL_TEXT, COL_SURFACE);
    draw_text(28, 105, line1, UI_FONT_BODY, COL_SECONDARY, COL_SURFACE);
    draw_text(28, 125, line2, UI_FONT_BODY, COL_SECONDARY, COL_SURFACE);
}
