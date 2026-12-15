#include <stdint.h>
#include "stm32h725xx.h"
#include "recovery_layout.h"
#include "display.h"

#define FLASH_KEY1 UINT32_C(0x45670123)
#define FLASH_KEY2 UINT32_C(0xCDEF89AB)
#define OPT_KEY1   UINT32_C(0x08192A3B)
#define OPT_KEY2   UINT32_C(0x4C5D6E7F)

#define FLASH_CR_LOCK  (1UL << 0)

#define FLASH_SR_WRPERR  (1UL << 17)
#define FLASH_SR_PGSERR  (1UL << 18)
#define FLASH_SR_STRBERR (1UL << 19)
#define FLASH_SR_INCERR  (1UL << 21)
#define FLASH_SR_OPERR   (1UL << 22)

#define BOOT_ADDR_ROM_DFU UINT32_C(0x1FF01FF0)

#define NORETURN __attribute__((noreturn))

#ifdef __clang__
#define OBF_MED __attribute__((annotate("obf: mba(prob=75), substitution(loop=2), split(num=3), bcf(prob=40)")))
#else
#define OBF_MED
#endif

static inline uint32_t masked_u32(uint32_t val_xor_key, uint32_t key) {
    __asm__ volatile ("" : "+r"(key));
    return key ^ val_xor_key;
}

static void recovery_show_error(const char *title, const char *line1, const char *line2);
static void hex32(uint32_t val, char *out);

__attribute__((noinline))
static void check_debugger(void) {
    const uint32_t dhcsr_addr = masked_u32(0xE000EDF0u ^ 0x3C9A11F4u, 0x3C9A11F4u);
    const uint32_t demcr_addr = masked_u32(0xE000EDFCu ^ 0x628144A3u, 0x628144A3u);
    const uint32_t fp_ctrl_addr = masked_u32(0xE0002000u ^ 0x49D27701u, 0x49D27701u);

    const uint32_t dhcsr = *(volatile const uint32_t *)(uintptr_t)dhcsr_addr;
    const uint32_t demcr = *(volatile const uint32_t *)(uintptr_t)demcr_addr;
    const uint32_t fp_ctrl = *(volatile const uint32_t *)(uintptr_t)fp_ctrl_addr;
    if ((dhcsr & 1u) != 0u || (demcr & (1u << 16)) != 0u || (fp_ctrl & 1u) != 0u) {
        for (;;) {
            __NOP();
        }
    }
}

void Reset_Handler(void) NORETURN;
void Fault_Handler(void) NORETURN;
static void recovery_main(void) NORETURN;

typedef void (*vector_fn_t)(void);

__attribute__((section(".isr_vector"), used, aligned(1024)))
const vector_fn_t recovery_vectors[16] = {
    (vector_fn_t)(uintptr_t)RECOVERY_STACK_TOP,
    Reset_Handler,
    Fault_Handler,
    Fault_Handler,
    Fault_Handler,
    Fault_Handler,
    Fault_Handler,
    0, 0, 0, 0,
    Fault_Handler,
    Fault_Handler,
    0,
    Fault_Handler,
    Fault_Handler
};

static void led_set_green(void) {
    RCC->AHB4ENR |= RCC_AHB4ENR_GPIOBEN | RCC_AHB4ENR_GPIOCEN;
    (void)RCC->AHB4ENR;

    GPIOB->MODER = (GPIOB->MODER & ~((3u << (4u * 2u)) | (3u << (5u * 2u))))
                 | (1u << (4u * 2u)) | (1u << (5u * 2u));
    GPIOC->MODER = (GPIOC->MODER & ~(3u << (8u * 2u))) | (1u << (8u * 2u));

    GPIOB->BSRR = (1u << 4) | (1u << (5u + 16u));
    GPIOC->BSRR = (1u << 8);
    __DSB();
}

static void halt(void) NORETURN;
static void halt(void) {
    for (;;) {
        __NOP();
    }
}

void Fault_Handler(void) {
    for (;;) {
        __NOP();
    }
}

void *memcpy(void *dest, const void *src, unsigned int n) {
    uint8_t *d = (uint8_t *)dest;
    const uint8_t *s = (const uint8_t *)src;
    while (n--) {
        *d++ = *s++;
    }
    return dest;
}

void *memset(void *dest, int c, unsigned int n) {
    uint8_t *d = (uint8_t *)dest;
    while (n--) {
        *d++ = (uint8_t)c;
    }
    return dest;
}

void __aeabi_memcpy(void *dest, const void *src, unsigned int n) {
    memcpy(dest, src, n);
}

void __aeabi_memcpy4(void *dest, const void *src, unsigned int n) {
    memcpy(dest, src, n);
}

void __aeabi_memclr(void *dest, unsigned int n) {
    memset(dest, 0, n);
}

void __aeabi_memclr4(void *dest, unsigned int n) {
    memset(dest, 0, n);
}

void Reset_Handler(void) {
    __disable_irq();
    SCB->VTOR = RECOVERY_BASE;
    __DSB();
    __ISB();
    recovery_main();
}

static void hex32(uint32_t val, char *out) {
    static const char hex_digits[] = "0123456789ABCDEF";
    out[0] = '0';
    out[1] = 'x';
    for (int i = 7; i >= 0; --i) {
        out[2 + (7 - i)] = hex_digits[(val >> (i * 4)) & 0xFu];
    }
    out[10] = '\0';
}

static void recovery_show_error(const char *title, const char *line1, const char *line2) {
    display_fill_rounded_rect(12, 40, 296, 166, COL_SURFACE, COL_BACKGROUND);
    display_fill_rounded_rect(28, 56, 28, 28, COL_RED, COL_SURFACE);
    display_draw_text(37, 59, "!", UI_FONT_TITLE, COL_TEXT, COL_RED);
    display_draw_text(68, 61, title, UI_FONT_TITLE, COL_TEXT, COL_SURFACE);
    display_draw_text(28, 105, line1, UI_FONT_BODY, COL_SECONDARY, COL_SURFACE);
    display_draw_text(28, 125, line2, UI_FONT_BODY, COL_SECONDARY, COL_SURFACE);
}

typedef struct {
    int cr_unlocked;
    int opt_unlocked;
    int timeout;
    int change_err;
    uint32_t optcr_val;
    uint32_t optsr_val;
    uint32_t flash_sr_val;
    uint32_t wpsn_after;
    uint32_t boot_after;
} opt_prg_result_t;

OBF_MED
static opt_prg_result_t program_rom_dfu_and_rdp0(void) {
    opt_prg_result_t res = {0};

    FLASH->CCR1 = 0x0FFE0000u;
    FLASH->OPTCCR = FLASH_OPTSR_OPTCHANGEERR;
    __DSB();
    __ISB();

    if ((FLASH->CR1 & FLASH_CR_LOCK) != 0u) {
        FLASH->KEYR1 = masked_u32(FLASH_KEY1 ^ 0x51A2B3C4u, 0x51A2B3C4u);
        __DSB();
        __ISB();
        FLASH->KEYR1 = masked_u32(FLASH_KEY2 ^ 0x61728394u, 0x61728394u);
        __DSB();
        __ISB();
    }
    res.cr_unlocked = ((FLASH->CR1 & FLASH_CR_LOCK) == 0u);
    if (!res.cr_unlocked) {
        return res;
    }

    if ((FLASH->OPTCR & FLASH_OPTCR_OPTLOCK) != 0u) {
        FLASH->OPTKEYR = masked_u32(OPT_KEY1 ^ 0x7A319C5Eu, 0x7A319C5Eu);
        __DSB();
        __ISB();
        FLASH->OPTKEYR = masked_u32(OPT_KEY2 ^ 0x2B48D1A3u, 0x2B48D1A3u);
        __DSB();
        __ISB();
    }
    res.optcr_val = FLASH->OPTCR;
    res.opt_unlocked = ((res.optcr_val & FLASH_OPTCR_OPTLOCK) == 0u);
    if (!res.opt_unlocked) {
        FLASH->CR1 |= FLASH_CR_LOCK;
        return res;
    }

    /* Set BOOT_ADD0/1 to ST System Memory (0x1FF0_0000), clear Bank 1 WRP, and regress RDP to 0xAA (Level 0). */
    uint32_t optsr_target = (FLASH->OPTSR_CUR & ~0x0000FF00u) | 0x0000AA00u;
    FLASH->WPSN_PRG = 0x000000FFu;
    FLASH->BOOT_PRG = BOOT_ADDR_ROM_DFU;
    FLASH->OPTSR_PRG = optsr_target;
    __DSB();
    __ISB();

    FLASH->OPTCCR = FLASH_OPTSR_OPTCHANGEERR;
    FLASH->CCR1 = 0x0FFE0000u;
    __DSB();
    __ISB();

    FLASH->OPTCR |= FLASH_OPTCR_OPTSTART;
    __DSB();
    __ISB();

    uint32_t iters = 0;
    while ((((FLASH->OPTCR & FLASH_OPTCR_OPTSTART) != 0u) ||
            ((FLASH->OPTSR_CUR & FLASH_OPTSR_OPT_BUSY) != 0u)) &&
           iters < 50000000u) {
        __NOP();
        ++iters;
    }
    if (iters >= 50000000u) {
        res.timeout = 1;
        FLASH->OPTCR |= FLASH_OPTCR_OPTLOCK;
        FLASH->CR1 |= FLASH_CR_LOCK;
        return res;
    }

    res.wpsn_after = FLASH->WPSN_CUR;
    res.optsr_val = FLASH->OPTSR_CUR;
    res.flash_sr_val = FLASH->SR1;
    res.boot_after = FLASH->BOOT_CUR;

    if ((res.optsr_val & FLASH_OPTSR_OPTCHANGEERR) != 0u) {
        res.change_err = 1;
    }

    FLASH->OPTCR |= FLASH_OPTCR_OPTLOCK;
    FLASH->CR1 |= FLASH_CR_LOCK;
    return res;
}

OBF_MED
static void recovery_main(void) {
    display_init();
    display_clear(COL_BACKGROUND);
    display_draw_text(12, 6, "LIBREHAX", UI_FONT_SMALL, COL_ACCENT, COL_BACKGROUND);
    display_draw_text(264, 6, "N0120", UI_FONT_SMALL, COL_SECONDARY, COL_BACKGROUND);
    display_fill_rect(12, 28, LCD_WIDTH - 24, 1, COL_TRACK);
    check_debugger();

    RCC->APB4ENR |= RCC_APB4ENR_SYSCFGEN;
    (void)RCC->APB4ENR;

    const uint32_t rdp = (SYSCFG->UR0 >> 16) & 0xFFu;
    const uint32_t secure = (SYSCFG->UR12 >> 16) & 1u;
    if ((rdp == 0xAA) || (rdp == 0xCCu) || (secure != 0u)) {
        // recovery_show_error("Unsupported state", "RDP level 0/2 or secure mode.", "Recovery stopped.");
        halt();
    }

    if (((FLASH->OPTSR_CUR & FLASH_OPTSR_OPT_BUSY) != 0u) ||
        ((FLASH->SR1 & (FLASH_SR_QW | FLASH_SR_BSY | FLASH_SR_CRC_BUSY)) != 0u)) {
        recovery_show_error("Error 1", "Recovery cannot continue.", "Recovery stopped."); // Flash controller busy / Flash or option bytes are active.
        halt();
    }

    display_fill_rounded_rect(12, 40, 296, 166, COL_SURFACE, COL_BACKGROUND);
    display_draw_text(28, 55, "Preparing recovery", UI_FONT_TITLE, COL_TEXT, COL_SURFACE);
    display_draw_text(28, 84, "Unlocking device...", UI_FONT_BODY, // Set readout protection to RDP 0
                      COL_SECONDARY, COL_SURFACE);
    display_draw_text(28, 104, "Stabilizing boot...", UI_FONT_BODY, // Set boot to ST ROM DFU
                      COL_SECONDARY, COL_SURFACE);
    display_fill_rect(28, 132, 264, 1, COL_TRACK);
    display_draw_text(28, 148, "Keep the device powered", UI_FONT_SMALL,
                      COL_SECONDARY, COL_SURFACE);

    opt_prg_result_t res = program_rom_dfu_and_rdp0();
    uint32_t rdp_after = (res.optsr_val >> 8) & 0xFFu;
    int ok = res.cr_unlocked && res.opt_unlocked && !res.timeout &&
             !res.change_err && (res.boot_after == BOOT_ADDR_ROM_DFU) &&
             (rdp_after == 0xAAu);

    char buf[16];
    if (!ok) {
        display_fill_rounded_rect(12, 40, 296, 166, COL_SURFACE, COL_BACKGROUND);
        display_draw_text(28, 53, "Setup failed", UI_FONT_TITLE, COL_RED, COL_SURFACE);
        display_draw_text(28, 82, "R1", UI_FONT_SMALL, COL_SECONDARY, COL_SURFACE); // OPTCR
        hex32(res.optcr_val, buf);
        display_draw_text(116, 80, buf, UI_FONT_BODY, COL_TEXT, COL_SURFACE);
        display_draw_text(28, 102, "R2", UI_FONT_SMALL, COL_SECONDARY, COL_SURFACE); // OPTSR
        hex32(res.optsr_val, buf);
        display_draw_text(116, 100, buf, UI_FONT_BODY, COL_TEXT, COL_SURFACE);
        display_draw_text(28, 122, "R3", UI_FONT_SMALL, COL_SECONDARY, COL_SURFACE); // BOOT
        hex32(res.boot_after, buf);
        display_draw_text(116, 120, buf, UI_FONT_BODY, COL_TEXT, COL_SURFACE);
        display_draw_text(28, 142, "R4", UI_FONT_SMALL, COL_SECONDARY, COL_SURFACE); // SR1
        hex32(res.flash_sr_val, buf);
        display_draw_text(116, 140, buf, UI_FONT_BODY, COL_TEXT, COL_SURFACE);
        halt();
    }

    led_set_green();
    display_fill_rounded_rect(12, 40, 296, 166, COL_SURFACE, COL_BACKGROUND);
    display_draw_text(28, 53, "Device ready", UI_FONT_TITLE, COL_GREEN, COL_SURFACE);
    display_draw_text(28, 81, "Unlocked device", UI_FONT_BODY, COL_TEXT, COL_SURFACE);
    display_draw_text(28, 101, "Stabilized boot", UI_FONT_BODY, COL_SECONDARY, COL_SURFACE);

    halt();
}
