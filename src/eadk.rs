#![allow(dead_code)]

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Color {
    pub rgb565: u16,
}

impl Color {
    pub const fn rgb565(r: u8, g: u8, b: u8) -> Self {
        Self {
            rgb565: (((r as u16) & 0xF8) << 8) | (((g as u16) & 0xFC) << 3) | ((b as u16) >> 3),
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}

pub mod display {
    use super::Color;

    pub const LCD_WIDTH: i32 = 320;
    pub const LCD_HEIGHT: i32 = 240;

    pub fn clear(color: Color) {
        unsafe {
            eadk_display_push_rect_uniform(
                0,
                LCD_WIDTH as u32 | ((LCD_HEIGHT as u32) << 16),
                u32::from(color.rgb565),
            );
        }
    }

    pub fn fill_rect(mut x: i32, mut y: i32, mut w: i32, mut h: i32, color: Color) {
        if x >= LCD_WIDTH || y >= LCD_HEIGHT || w <= 0 || h <= 0 {
            return;
        }
        if x < 0 {
            w += x;
            x = 0;
        }
        if y < 0 {
            h += y;
            y = 0;
        }
        if x + w > LCD_WIDTH {
            w = LCD_WIDTH - x;
        }
        if y + h > LCD_HEIGHT {
            h = LCD_HEIGHT - y;
        }
        if w <= 0 || h <= 0 {
            return;
        }
        unsafe {
            eadk_display_push_rect_uniform(
                x as u16 as u32 | ((y as u16 as u32) << 16),
                w as u16 as u32 | ((h as u16 as u32) << 16),
                u32::from(color.rgb565),
            );
        }
    }

    pub fn push_rect(x: u16, y: u16, width: u16, height: u16, pixels: &[Color]) {
        unsafe {
            eadk_display_push_rect(
                u32::from(x) | (u32::from(y) << 16),
                u32::from(width) | (u32::from(height) << 16),
                pixels.as_ptr(),
            );
        }
    }

    pub fn draw_string(
        text: *const u8,
        x: u16,
        y: u16,
        large: bool,
        foreground: Color,
        background: Color,
    ) {
        unsafe {
            eadk_display_draw_string(
                text,
                u32::from(x) | (u32::from(y) << 16),
                large,
                u32::from(foreground.rgb565),
                u32::from(background.rgb565),
            );
        }
    }

    extern "C" {
        fn eadk_display_push_rect_uniform(rect_xy: u32, rect_wh: u32, color: u32);
        fn eadk_display_push_rect(rect_xy: u32, rect_wh: u32, pixels: *const Color);
        fn eadk_display_draw_string(
            text: *const u8,
            point_xy: u32,
            large_font: bool,
            text_color: u32,
            background_color: u32,
        );
    }
}
