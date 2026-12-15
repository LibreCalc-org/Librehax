use crate::arch;
use core::ptr;

const RECOVERY_BINARY_LIMIT: u32 = 0x0003_0000;

const RCC_APB4ENR: u32 = 0x5802_44F4;
const RCC_APB4ENR_SYSCFGEN: u32 = 1 << 1;

const SYSCFG_UR0: u32 = 0x5800_0700;
const SYSCFG_UR2: u32 = 0x5800_0708;
const SYSCFG_UR3: u32 = 0x5800_070C;
const SYSCFG_UR12: u32 = 0x5800_0730;

const FLASH_SR1: u32 = 0x5200_2010;
const FLASH_OPTSR_CUR: u32 = 0x5200_201C;
const FLASH_SR_BSY: u32 = 1 << 0;
const FLASH_SR_QW: u32 = 1 << 2;
const FLASH_SR_CRC_BUSY: u32 = 1 << 3;
const FLASH_OPTSR_OPT_BUSY: u32 = 1 << 0;

const RECOVERY_HANDOFF_MAGIC: u32 = 0x5245_4356;

#[no_mangle]
#[used]
static __librehax_recovery_bin: [u8; include_bytes!(concat!(env!("OUT_DIR"), "/recovery.bin")).len()] =
    *include_bytes!(concat!(env!("OUT_DIR"), "/recovery.bin"));

#[no_mangle]
#[used]
pub(crate) static mut __librehax_recovery_plan: [u32; 4] = [0; 4];

#[inline(always)]
unsafe fn read(addr: u32) -> u32 {
    ptr::read_volatile(addr as *const u32)
}

#[inline(always)]
unsafe fn write(addr: u32, value: u32) {
    ptr::write_volatile(addr as *mut u32, value);
}

core::arch::global_asm!(
    ".syntax unified",
    ".thumb",
    ".global __librehax_copy_recovery_and_reset",
    ".type __librehax_copy_recovery_and_reset,%function",
    ".thumb_func",
    "__librehax_copy_recovery_and_reset:",
    // r0=old_ur2, r1=old_ur3, r2=bin_len, r3=bin_ptr.
    // Never return to VM code: AXI SRAM overlaps the app's live image/VM state.
    "ldr sp, =0x2001ff00",
    "mov r8, r0",
    "mov r9, r1",
    "mov r4, r3",
    "ldr r5, =0x24000000",
    "mov r7, r2",
    "movs r6, #0",
    ".Llibrehax_copy_loop:",
    "cmp r6, r7",
    "bhs .Llibrehax_clear_recovery_tail",
    "ldrb r0, [r4, r6]",
    "strb r0, [r5, r6]",
    "adds r6, r6, #1",
    "b .Llibrehax_copy_loop",
    ".Llibrehax_clear_recovery_tail:",
    "ldr r6, =0x32000",
    "subs r6, r6, r7",
    "add r4, r5, r7",
    "movs r0, #0",
    ".Llibrehax_clear_recovery_words:",
    "cmp r6, #0",
    "beq .Llibrehax_verify_image",
    "str r0, [r4], #4",
    "subs r6, r6, #4",
    "b .Llibrehax_clear_recovery_words",
    ".Llibrehax_verify_image:",
    "ldr r0, [r5, #0]",
    "ldr r1, =0x24032000",
    "cmp r0, r1",
    "bne .Llibrehax_reset",
    "ldr r0, [r5, #4]",
    "tst r0, #1",
    "beq .Llibrehax_reset",
    "bic r0, r0, #1",
    "cmp r0, r5",
    "blo .Llibrehax_reset",
    "add r1, r5, r7",
    "cmp r0, r1",
    "bhs .Llibrehax_reset",
    ".Llibrehax_copy_done:",
    // Clean the destination before changing the boot address and resetting.
    "ldr r4, =0xe000ed14",
    "ldr r0, [r4]",
    "ldr r1, =0x10000",
    "tst r0, r1",
    "beq .Llibrehax_cache_clean_done",
    "dsb sy",
    "ldr r4, =0x24000000",
    "ldr r5, =0xe000ef68",
    "ldr r6, =0x24032000",
    ".Llibrehax_cache_clean_loop:",
    "str r4, [r5]",
    "adds r4, r4, #32",
    "cmp r4, r6",
    "blo .Llibrehax_cache_clean_loop",
    "dsb sy",
    ".Llibrehax_cache_clean_done:",
    // Redirect both boot aliases. If readback fails, restore them and reboot to Epsilon.
    "ldr r4, =0x58000708",
    "ldr r5, =0x5800070c",
    "ldr r0, =0x0000ffff",
    "and r1, r8, r0",
    "ldr r2, =0x24000000",
    "orrs r1, r2",
    "str r1, [r4]",
    // BOOT_ADD1 occupies UR3[15:0]; preserve the upper reserved bits.
    "ldr r1, =0x0000ffff",
    "bic r2, r9, r1",
    "ldr r1, =0x00002400",
    "orrs r2, r1",
    "str r2, [r5]",
    "dsb sy",
    "ldr r0, [r4]",
    "lsrs r0, r0, #16",
    "ldr r1, =0x2400",
    "cmp r0, r1",
    "bne .Llibrehax_restore_boot",
    "ldr r0, [r5]",
    "uxth r0, r0",
    "ldr r1, =0x2400",
    "cmp r0, r1",
    "beq .Llibrehax_reset",
    ".Llibrehax_restore_boot:",
    "str r8, [r4]",
    "str r9, [r5]",
    "dsb sy",
    ".Llibrehax_reset:",
    "ldr r0, =0xe000ed0c",
    "ldr r1, [r0]",
    "and r1, r1, #0x700",
    "ldr r2, =0x05fa0004",
    "orrs r1, r2",
    "str r1, [r0]",
    "dsb sy",
    ".Llibrehax_reset_wait:",
    "b .Llibrehax_reset_wait",
    ".ltorg",
    ".size __librehax_copy_recovery_and_reset, .-__librehax_copy_recovery_and_reset",
    ".global __librehax_post_vm_main",
    ".type __librehax_post_vm_main,%function",
    ".thumb_func",
    "__librehax_post_vm_main:",
    // This startup bridge runs after virtualized Rust main has unwound. The
    // reset helper then cannot destroy a live VM frame or dispatch table.
    "ldr r3, ={recovery_plan}",
    "ldr r0, [r3]",
    "ldr r1, =0x52454356",
    "cmp r0, r1",
    "bne .Llibrehax_post_vm_return",
    "ldr r0, [r3, #4]",
    "ldr r1, [r3, #8]",
    "ldr r2, [r3, #12]",
    "ldr r3, ={recovery_bin}",
    "cpsid i",
    "dsb sy",
    "ldr r4, =0xe000ed94",
    "movs r12, #0",
    "str r12, [r4]",
    "dsb sy",
    "isb sy",
    "b __librehax_copy_recovery_and_reset",
    ".Llibrehax_post_vm_return:",
    "bx lr",
    ".ltorg",
    ".size __librehax_post_vm_main, .-__librehax_post_vm_main",
    recovery_plan = sym __librehax_recovery_plan,
    recovery_bin = sym __librehax_recovery_bin,
);

/// Stages the recovery handoff plan in `.bss` for the native post-VM reset bridge.
///
/// The startup bridge performs the final copy/reset after virtualized `main`
/// returns, so the operation cannot overwrite a live VM frame. Must be called
/// from privileged Thread mode.
#[inline(never)]
pub unsafe fn launch_sram_recovery() -> i32 {
    let plan = ptr::addr_of_mut!(__librehax_recovery_plan).cast::<u32>();
    ptr::write_volatile(plan, 0);

    let ipsr = arch::read_ipsr();
    let control = arch::read_control();
    if ipsr != 0 || (control & 1) != 0 {
        return -1;
    }

    let bin_len = __librehax_recovery_bin.len();
    if bin_len < 8 || bin_len > RECOVERY_BINARY_LIMIT as usize || bin_len & 3 != 0 {
        return -2;
    }

    write(RCC_APB4ENR, read(RCC_APB4ENR) | RCC_APB4ENR_SYSCFGEN);
    let _ = read(RCC_APB4ENR);

    let rdp = (read(SYSCFG_UR0) >> 16) & 0xFF;
    let secure = (read(SYSCFG_UR12) >> 16) & 1;
    // Allow only RDP Level 1 (reject RDP0 = 0xAA, RDP2 = 0xCC, and secure mode).
    if rdp == 0xAA || rdp == 0xCC || secure != 0 {
        return -3;
    }

    if (read(FLASH_OPTSR_CUR) & FLASH_OPTSR_OPT_BUSY) != 0
        || (read(FLASH_SR1) & (FLASH_SR_QW | FLASH_SR_BSY | FLASH_SR_CRC_BUSY)) != 0
    {
        return -4;
    }

    let old_ur2 = read(SYSCFG_UR2);
    let old_ur3 = read(SYSCFG_UR3);

    ptr::write_volatile(plan.add(1), old_ur2);
    ptr::write_volatile(plan.add(2), old_ur3);
    ptr::write_volatile(plan.add(3), bin_len as u32);
    ptr::write_volatile(plan, RECOVERY_HANDOFF_MAGIC);
    0
}
