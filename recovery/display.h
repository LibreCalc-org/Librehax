#ifndef RECOVERY_DISPLAY_H
#define RECOVERY_DISPLAY_H

#include <stdint.h>
#include "stm32h725xx.h"
#include "recovery_fonts.h"

#define RGB565(r, g, b) ((uint16_t)((((r) & 0xF8u) << 8) | (((g) & 0xFCu) << 3) | ((b) >> 3)))

#define COL_BACKGROUND RGB565(23, 23, 23)
#define COL_SURFACE    RGB565(38, 38, 38)
#define COL_TRACK      RGB565(64, 64, 64)
#define COL_TEXT       RGB565(245, 245, 245)
#define COL_SECONDARY  RGB565(163, 163, 163)
#define COL_ACCENT     RGB565(56, 189, 248)
#define COL_RED        RGB565(244, 63, 94)
#define COL_GREEN      RGB565(5, 150, 105)

#define LCD_WIDTH  320
#define LCD_HEIGHT 240
#define LCD_CMD    (*(volatile uint16_t *)0x60000000UL)
#define LCD_DATA   (*(volatile uint16_t *)0x60020000UL)

static void delay_us(uint32_t us) {
    /* 64 ticks = 1 us at 64 MHz HSI */
    SYST_RVR = 64u - 1u;
    SYST_CVR = 0u;
    SYST_CSR = 0x05u;
    for (uint32_t i = 0; i < us; ++i) {
        while ((SYST_CSR & (1u << 16)) == 0u) {
            __NOP();
        }
    }
    SYST_CSR = 0u;
}

static void delay_ms(uint32_t ms) {
    /* 64,000 ticks = 1 ms at 64 MHz HSI after SYSRESETREQ */
    SYST_RVR = 64000u - 1u;
    SYST_CVR = 0u;
    SYST_CSR = 0x05u;
    for (uint32_t i = 0; i < ms; ++i) {
        while ((SYST_CSR & (1u << 16)) == 0u) {
            __NOP();
        }
    }
    SYST_CSR = 0u;
}

static void lcd_write_reg(uint8_t cmd, const uint8_t *data, uint32_t len) {
    LCD_CMD = cmd;
    for (uint32_t i = 0; i < len; ++i) {
        LCD_DATA = data[i];
    }
}

static void backlight_set_level(uint8_t level) {
    const uint8_t max_level = 15u;
    if (level > max_level) level = max_level;
    GPIOD->BSRR = (1u << 3);
    delay_us(50u);
    uint32_t pulses = (uint32_t)((max_level + max_level + 1u - level) & max_level);
    for (uint32_t i = 0; i < pulses; ++i) {
        GPIOD->BSRR = (1u << (3u + 16u));
        delay_us(20u);
        GPIOD->BSRR = (1u << 3);
        delay_us(20u);
    }
}

static void gpio_set_af(GPIO_TypeDef *port, uint32_t pin, uint32_t af) {
    uint32_t shift2 = pin * 2u;
    port->OSPEEDR = (port->OSPEEDR & ~(3u << shift2)) | (1u << shift2);
    port->MODER = (port->MODER & ~(3u << shift2)) | (2u << shift2);
    uint32_t reg = pin >> 3;
    uint32_t shift4 = (pin & 7u) * 4u;
    port->AFR[reg] = (port->AFR[reg] & ~(0xFu << shift4)) | (af << shift4);
}

static void lcd_hw_init(void) {
    /* Map FMC 0x6000_0000 (256 MB) as Device/XN so Cortex-M7 doesn't coalesce or reorder LCD writes */
    __DSB();
    *(volatile uint32_t *)0xE000ED94UL = 0u;
    *(volatile uint32_t *)0xE000ED98UL = 0u;
    *(volatile uint32_t *)0xE000ED9CUL = 0x60000000UL;
    *(volatile uint32_t *)0xE000EDA0UL = (1u << 28) | (1u << 24) | (2u << 19) | (27u << 1) | 1u;
    *(volatile uint32_t *)0xE000ED94UL = 5u;
    __DSB();
    __ISB();

    RCC->AHB4ENR |= RCC_AHB4ENR_GPIOAEN | RCC_AHB4ENR_GPIOBEN |
                    RCC_AHB4ENR_GPIOCEN | RCC_AHB4ENR_GPIODEN |
                    RCC_AHB4ENR_GPIOEEN;
    (void)RCC->AHB4ENR;
    RCC->AHB3ENR |= RCC_AHB3ENR_FMCEN;
    (void)RCC->AHB3ENR;

    /* FMC 16-bit 8080 LCD pins (N0120) */
    static const uint8_t pa_af12[] = {4, 5};
    for (uint32_t i = 0; i < sizeof(pa_af12); ++i) gpio_set_af(GPIOA, pa_af12[i], 12u);
    static const uint8_t pb_af12[] = {14, 15};
    for (uint32_t i = 0; i < sizeof(pb_af12); ++i) gpio_set_af(GPIOB, pb_af12[i], 12u);
    gpio_set_af(GPIOC, 0u, 1u);
    gpio_set_af(GPIOC, 7u, 9u);
    gpio_set_af(GPIOC, 12u, 1u);
    static const uint8_t pd_af12[] = {0, 1, 4, 5, 8, 9, 10, 11, 14, 15};
    for (uint32_t i = 0; i < sizeof(pd_af12); ++i) gpio_set_af(GPIOD, pd_af12[i], 12u);
    gpio_set_af(GPIOD, 2u, 1u);
    static const uint8_t pe_af12[] = {7, 8};
    for (uint32_t i = 0; i < sizeof(pe_af12); ++i) gpio_set_af(GPIOE, pe_af12[i], 12u);

    /* Power / enable pins (N0120) */
    GPIOE->MODER = (GPIOE->MODER & ~((3u << 8) | (3u << 10))) | (1u << 8) | (1u << 10);
    GPIOE->BSRR = (1u << 4) | (1u << 5);
    GPIOC->MODER = (GPIOC->MODER & ~(3u << 26)) | (1u << 26);
    GPIOC->BSRR = (1u << 13);

    /* Backlight pin PD3 (N0120) */
    GPIOD->MODER = (GPIOD->MODER & ~(3u << 6)) | (1u << 6);
    GPIOD->OTYPER &= ~(1u << 3);
    GPIOD->OSPEEDR = (GPIOD->OSPEEDR & ~(3u << 6)) | (1u << 6);

    /* Configure FMC Bank 1 NOR/PSRAM (16-bit, extended mode) */
    FMC_BCR1 = 0x00005010u;
    FMC_BTR1 = 0x0000430Fu;
    FMC_BWTR1 = 0x00000606u;
    FMC_BCR1 |= (1u << 31) | 1u;
    __DSB();

    delay_ms(120);

    /* ST7789V initialization (matches LibreCalc) */
    LCD_CMD = 0x01u; /* SWRESET */
    delay_ms(5);
    LCD_CMD = 0x11u; /* SLPOUT */
    delay_ms(120);

    LCD_CMD = 0x04u; /* RDDID */
    (void)LCD_DATA;
    uint32_t id = 0u;
    for (int i = 0; i < 3; ++i) {
        id = (id << 8) | (uint32_t)(LCD_DATA & 0xFFu);
    }

    static const uint8_t colmod = 0x55u;
    static const uint8_t teon = 0x00u;
    static const uint8_t madctl = 0xA0u;
    lcd_write_reg(0x3Au, &colmod, 1u);
    lcd_write_reg(0x35u, &teon, 1u);
    lcd_write_reg(0x36u, &madctl, 1u);

    int full = -1;
    uint8_t frame_rate = 0x05u;
    int pos_gamma = -1;
    int neg_gamma = -1;
    switch (id) {
        case 0x4E4101u:
        case 0x4E4105u:
        case 0x4E4106u:
        case 0x4E4801u:
            frame_rate = 0x1Eu; pos_gamma = 0; neg_gamma = 0; break;
        case 0x4E4102u:
            full = 0; frame_rate = 0x05u; pos_gamma = 1; neg_gamma = 1; break;
        case 0x4E4601u:
            frame_rate = 0x05u; pos_gamma = 4; neg_gamma = 4; break;
        case 0x4E4901u:
        case 0x4E4902u:
            full = 1; frame_rate = 0x0Fu; pos_gamma = 5; neg_gamma = 6; break;
        case 0x4E5401u:
            full = 0; frame_rate = 0x05u; pos_gamma = 2; neg_gamma = 3; break;
        default:
            break;
    }

    if (full >= 0) {
        static const uint8_t voltages[2][3] = {
            {0x35u, 0x3Cu, 0x10u},
            {0x57u, 0x1Cu, 0x0Fu}
        };
        static const uint8_t porch[5] = {0x0Cu, 0x0Cu, 0x00u, 0x33u, 0x33u};
        static const uint8_t c0 = 0x2Cu, c2 = 0x01u, c4 = 0x20u;
        static const uint8_t pwctrl[2] = {0xA4u, 0xA1u};
        lcd_write_reg(0xB2u, porch, 5u);
        lcd_write_reg(0xC0u, &c0, 1u);
        lcd_write_reg(0xC2u, &c2, 1u);
        lcd_write_reg(0xC4u, &c4, 1u);
        lcd_write_reg(0xD0u, pwctrl, 2u);
        lcd_write_reg(0xB7u, &voltages[full][0], 1u);
        lcd_write_reg(0xBBu, &voltages[full][1], 1u);
        lcd_write_reg(0xC3u, &voltages[full][2], 1u);
    }
    lcd_write_reg(0xC6u, &frame_rate, 1u);
    if (pos_gamma >= 0) {
        static const uint8_t gamma[7][14] = {
            {0xA2, 0x0A, 0x11, 0x0A, 0x0C, 0x1A, 0x34, 0x22, 0x4D, 0x28, 0x15, 0x13, 0x29, 0x2D},
            {0xF0, 0x09, 0x0F, 0x08, 0x07, 0x03, 0x28, 0x11, 0x3C, 0x17, 0x12, 0x11, 0x28, 0x2D},
            {0xF0, 0x0D, 0x12, 0x09, 0x08, 0x14, 0x2D, 0x22, 0x43, 0x38, 0x17, 0x19, 0x2C, 0x30},
            {0xF0, 0x09, 0x0D, 0x0A, 0x09, 0x05, 0x29, 0x43, 0x40, 0x39, 0x18, 0x16, 0x2E, 0x2E},
            {0xC4, 0x0C, 0x13, 0x0C, 0x0E, 0x3C, 0x36, 0x44, 0x4F, 0x3A, 0x17, 0x15, 0x2B, 0x2F},
            {0xF0, 0x02, 0x08, 0x06, 0x07, 0x06, 0x31, 0x43, 0x48, 0x36, 0x12, 0x12, 0x2B, 0x34},
            {0xF0, 0x08, 0x0C, 0x0B, 0x09, 0x23, 0x31, 0x33, 0x47, 0x37, 0x14, 0x14, 0x2C, 0x32},
        };
        lcd_write_reg(0xE0u, gamma[pos_gamma], 14u);
        lcd_write_reg(0xE1u, gamma[neg_gamma], 14u);
    }

    LCD_CMD = 0x21u; /* INVON */
    LCD_CMD = 0x29u; /* DISPON */
    delay_ms(20);
    backlight_set_level(10u);
}

static void display_set_window(uint16_t x0, uint16_t y0, uint16_t x1, uint16_t y1) {
    LCD_CMD = 0x2Au;
    LCD_DATA = x0 >> 8;
    LCD_DATA = x0 & 0xFFu;
    LCD_DATA = x1 >> 8;
    LCD_DATA = x1 & 0xFFu;

    LCD_CMD = 0x2Bu;
    LCD_DATA = y0 >> 8;
    LCD_DATA = y0 & 0xFFu;
    LCD_DATA = y1 >> 8;
    LCD_DATA = y1 & 0xFFu;

    LCD_CMD = 0x2Cu;
}

static void display_fill_rect(int x, int y, int w, int h, uint16_t color) {
    if (x >= LCD_WIDTH || y >= LCD_HEIGHT || w <= 0 || h <= 0) return;
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > LCD_WIDTH)  { w = LCD_WIDTH - x; }
    if (y + h > LCD_HEIGHT) { h = LCD_HEIGHT - y; }
    if (w <= 0 || h <= 0) return;

    display_set_window((uint16_t)x, (uint16_t)y,
                       (uint16_t)(x + w - 1), (uint16_t)(y + h - 1));
    uint32_t total = (uint32_t)w * (uint32_t)h;
    while (total--) {
        LCD_DATA = color;
    }
}

static void display_clear(uint16_t color) {
    display_fill_rect(0, 0, LCD_WIDTH, LCD_HEIGHT, color);
}

static void display_fill_rounded_rect(int x, int y, int w, int h, uint16_t color,
                                     uint16_t background) {
    static const uint8_t inset[12] = {8, 6, 5, 4, 3, 3, 2, 2, 1, 1, 0, 0};
    display_fill_rect(x, y, w, h, color);
    for (int row = 0; row < 12; ++row) {
        const int pad = inset[row];
        if (pad == 0) continue;
        display_fill_rect(x, y + row, pad, 1, background);
        display_fill_rect(x + w - pad, y + row, pad, 1, background);
        display_fill_rect(x, y + h - 1 - row, pad, 1, background);
        display_fill_rect(x + w - pad, y + h - 1 - row, pad, 1, background);
    }
}

static uint16_t display_blend565(uint16_t foreground, uint16_t background, uint8_t alpha) {
    const uint16_t inverse = 15u - alpha;
    const uint16_t red = ((((foreground >> 11) & 31u) * alpha +
                           ((background >> 11) & 31u) * inverse + 7u) / 15u) << 11;
    const uint16_t green = ((((foreground >> 5) & 63u) * alpha +
                             ((background >> 5) & 63u) * inverse + 7u) / 15u) << 5;
    const uint16_t blue = (((foreground & 31u) * alpha +
                            (background & 31u) * inverse + 7u) / 15u);
    return red | green | blue;
}

static void display_draw_text(int x, int y, const char *text, unsigned font_index,
                              uint16_t foreground, uint16_t background) {
    if (font_index >= UI_FONT_COUNT) font_index = UI_FONT_BODY;
    const recovery_font_t *font = &recovery_fonts[font_index];
    int cursor_x = x;
    int cursor_y = y;
    while (*text != '\0') {
        const uint8_t code = (uint8_t)*text++;
        if (code == '\n') {
            cursor_x = x;
            cursor_y += font->line_height;
            continue;
        }
        const uint8_t character = code < 0x20u || code > 0x7eu ? (uint8_t)'?' : code;
        const recovery_glyph_t *glyph = &font->glyphs[character - 0x20u];
        const int left = cursor_x + glyph->left;
        const int top = cursor_y + glyph->top;
        if (glyph->width != 0u && glyph->height != 0u && left >= 0 && top >= 0 &&
            left + glyph->width <= LCD_WIDTH && top + glyph->height <= LCD_HEIGHT) {
            display_set_window((uint16_t)left, (uint16_t)top,
                               (uint16_t)(left + glyph->width - 1u),
                               (uint16_t)(top + glyph->height - 1u));
            const uint32_t pixels = (uint32_t)glyph->width * glyph->height;
            for (uint32_t pixel = 0; pixel < pixels; ++pixel) {
                const uint8_t packed = font->bits[glyph->offset + pixel / 2u];
                const uint8_t alpha = (packed >> ((pixel & 1u) * 4u)) & 15u;
                LCD_DATA = display_blend565(foreground, background, alpha);
            }
        }
        cursor_x += glyph->advance;
    }
}

static void display_init(void) {
    lcd_hw_init();
    display_set_window(0, 0, LCD_WIDTH - 1, LCD_HEIGHT - 1);
}

#endif
