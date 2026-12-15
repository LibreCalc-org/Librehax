use core::ptr::{read_volatile, write_volatile};

const RCC_APB4ENR: *mut u32 = 0x5802_44f4 as *mut u32;
const SYSCFGEN: u32 = 1 << 1;
const SYSCFG_UR2: *mut u32 = 0x5800_0708 as *mut u32;
const SYSCFG_UR3: *mut u32 = 0x5800_070c as *mut u32;
const MPU_CTRL: *mut u32 = 0xe000_ed94 as *mut u32;
const SCB_AIRCR: *mut u32 = 0xe000_ed0c as *mut u32;
const SYSTEM_ROM: u32 = 0x1ff0_0000;

/// Select ROM for either BOOT0 state and reset. Returns only if readback fails.
///
/// # Safety
/// Requires privileged thread execution. Temporarily disables interrupts and MPU.
pub unsafe fn boot_to_system_rom() {
    let primask: u32;
    core::arch::asm!(
        "mrs {value}, PRIMASK",
        "cpsid i",
        "dsb sy",
        value = out(reg) primask,
        options(nostack, preserves_flags)
    );
    let mpu = read_volatile(MPU_CTRL);
    write_volatile(MPU_CTRL, 0);
    core::arch::asm!("dsb sy", "isb sy", options(nostack, preserves_flags));

    write_volatile(RCC_APB4ENR, read_volatile(RCC_APB4ENR) | SYSCFGEN);
    let _ = read_volatile(RCC_APB4ENR);
    // These writable shadows select a warm-reset boot without programming option bytes.
    let ur2 = read_volatile(SYSCFG_UR2);
    let ur3 = read_volatile(SYSCFG_UR3);
    write_volatile(SYSCFG_UR2, (ur2 & 0x0000_ffff) | SYSTEM_ROM);
    write_volatile(SYSCFG_UR3, (ur3 & 0xffff_0000) | (SYSTEM_ROM >> 16));
    core::arch::asm!("dsb sy", options(nostack, preserves_flags));

    if read_volatile(SYSCFG_UR2) & 0xffff_0000 != SYSTEM_ROM
        || read_volatile(SYSCFG_UR3) & 0x0000_ffff != SYSTEM_ROM >> 16
    {
        write_volatile(SYSCFG_UR2, ur2);
        write_volatile(SYSCFG_UR3, ur3);
        write_volatile(MPU_CTRL, mpu);
        core::arch::asm!(
            "dsb sy",
            "isb sy",
            "msr PRIMASK, {value}",
            value = in(reg) primask,
            options(nostack, preserves_flags)
        );
        return;
    }

    core::arch::asm!("dsb sy", options(nostack, preserves_flags));
    write_volatile(SCB_AIRCR, (read_volatile(SCB_AIRCR) & 0x700) | 0x05fa_0004);
    core::arch::asm!("dsb sy", options(nostack, preserves_flags));
    loop {
        core::hint::spin_loop();
    }
}
