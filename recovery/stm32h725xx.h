#ifndef STM32H725XX_MIN_H
#define STM32H725XX_MIN_H

#include <stdint.h>

#ifndef __IO
#define __IO volatile
#endif

static inline void __disable_irq(void) {
    __asm__ volatile ("cpsid i" ::: "memory");
}

static inline void __DSB(void) {
    __asm__ volatile ("dsb sy" ::: "memory");
}

static inline void __ISB(void) {
    __asm__ volatile ("isb sy" ::: "memory");
}

static inline void __NOP(void) {
    __asm__ volatile ("nop");
}

typedef struct {
    __IO uint32_t CPUID;
    __IO uint32_t ICSR;
    __IO uint32_t VTOR;
    __IO uint32_t AIRCR;
    __IO uint32_t SCR;
    __IO uint32_t CCR;
    __IO uint8_t  SHP[12];
    __IO uint32_t SHCSR;
    __IO uint32_t CFSR;
    __IO uint32_t HFSR;
    __IO uint32_t DFSR;
    __IO uint32_t MMFAR;
    __IO uint32_t BFAR;
    __IO uint32_t AFSR;
} SCB_Type;

#define SCB_BASE (0xE000ED00UL)
#define SCB ((SCB_Type *)SCB_BASE)

static inline void NVIC_SystemReset(void) {
    __DSB();
    SCB->AIRCR = ((0x5FAUL << 16) | (SCB->AIRCR & (7UL << 8)) | (1UL << 2));
    __DSB();
    for (;;) {
        __NOP();
    }
}

typedef struct {
    __IO uint32_t RESERVED0[52];
    __IO uint32_t RSR;
    __IO uint32_t AHB3ENR;
    __IO uint32_t AHB1ENR;
    __IO uint32_t AHB2ENR;
    __IO uint32_t AHB4ENR;
    __IO uint32_t RESERVED2[4];
    __IO uint32_t APB4ENR;
} RCC_TypeDef;

#define RCC_BASE (0x58024400UL)
#define RCC ((RCC_TypeDef *)RCC_BASE)
#define RCC_AHB3ENR_FMCEN (1UL << 12)
#define RCC_AHB4ENR_GPIOAEN (1UL << 0)
#define RCC_AHB4ENR_GPIOBEN (1UL << 1)
#define RCC_AHB4ENR_GPIOCEN (1UL << 2)
#define RCC_AHB4ENR_GPIODEN (1UL << 3)
#define RCC_AHB4ENR_GPIOEEN (1UL << 4)
#define RCC_APB4ENR_SYSCFGEN (1UL << 1)

typedef struct {
    __IO uint32_t MODER;
    __IO uint32_t OTYPER;
    __IO uint32_t OSPEEDR;
    __IO uint32_t PUPDR;
    __IO uint32_t IDR;
    __IO uint32_t ODR;
    __IO uint32_t BSRR;
    __IO uint32_t LCKR;
    __IO uint32_t AFR[2];
} GPIO_TypeDef;

#define GPIOA_BASE (0x58020000UL)
#define GPIOB_BASE (0x58020400UL)
#define GPIOC_BASE (0x58020800UL)
#define GPIOD_BASE (0x58020C00UL)
#define GPIOE_BASE (0x58021000UL)
#define GPIOA ((GPIO_TypeDef *)GPIOA_BASE)
#define GPIOB ((GPIO_TypeDef *)GPIOB_BASE)
#define GPIOC ((GPIO_TypeDef *)GPIOC_BASE)
#define GPIOD ((GPIO_TypeDef *)GPIOD_BASE)
#define GPIOE ((GPIO_TypeDef *)GPIOE_BASE)

#define SYST_CSR (*(volatile uint32_t *)0xE000E010UL)
#define SYST_RVR (*(volatile uint32_t *)0xE000E014UL)
#define SYST_CVR (*(volatile uint32_t *)0xE000E018UL)

#define FMC_BCR1 (*(volatile uint32_t *)0x52004000UL)
#define FMC_BTR1 (*(volatile uint32_t *)0x52004004UL)
#define FMC_BWTR1 (*(volatile uint32_t *)0x52004104UL)

typedef struct {
    __IO uint32_t RESERVED0[192];
    __IO uint32_t UR0;
    __IO uint32_t UR1;
    __IO uint32_t UR2;
    __IO uint32_t UR3;
    __IO uint32_t RESERVED1[8];
    __IO uint32_t UR12;
} SYSCFG_TypeDef;

#define SYSCFG_BASE (0x58000400UL)
#define SYSCFG ((SYSCFG_TypeDef *)SYSCFG_BASE)

typedef struct {
    __IO uint32_t ACR;
    __IO uint32_t KEYR1;
    __IO uint32_t OPTKEYR;
    __IO uint32_t CR1;
    __IO uint32_t SR1;
    __IO uint32_t CCR1;
    __IO uint32_t OPTCR;
    __IO uint32_t OPTSR_CUR;
    __IO uint32_t OPTSR_PRG;
    __IO uint32_t OPTCCR;
    __IO uint32_t PRAR_CUR;
    __IO uint32_t PRAR_PRG;
    __IO uint32_t SCAR_CUR;
    __IO uint32_t SCAR_PRG;
    __IO uint32_t WPSN_CUR;
    __IO uint32_t WPSN_PRG;
    __IO uint32_t BOOT_CUR;
    __IO uint32_t BOOT_PRG;
    __IO uint32_t RESERVED0[10];
    __IO uint32_t OPTSR2_CUR;
    __IO uint32_t OPTSR2_PRG;
} FLASH_TypeDef;

#define FLASH_BASE (0x52002000UL)
#define FLASH ((FLASH_TypeDef *)FLASH_BASE)

#define FLASH_SR_BSY (1UL << 0)
#define FLASH_SR_QW (1UL << 2)
#define FLASH_SR_CRC_BUSY (1UL << 3)

#define FLASH_OPTCR_OPTLOCK (1UL << 0)
#define FLASH_OPTCR_OPTSTART (1UL << 1)

#define FLASH_OPTSR_OPT_BUSY (1UL << 0)
#define FLASH_OPTSR_OPTCHANGEERR (1UL << 30)

#endif
