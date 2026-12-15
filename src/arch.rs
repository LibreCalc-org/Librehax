core::arch::global_asm!(
    ".syntax unified",
    ".thumb",
    ".global __librehax_arch_dsb",
    ".type __librehax_arch_dsb,%function",
    ".thumb_func",
    "__librehax_arch_dsb:",
    "dsb sy",
    "bx lr",
    ".size __librehax_arch_dsb, .-__librehax_arch_dsb",
    ".global __librehax_arch_dsb_isb",
    ".type __librehax_arch_dsb_isb,%function",
    ".thumb_func",
    "__librehax_arch_dsb_isb:",
    "dsb sy",
    "isb sy",
    "bx lr",
    ".size __librehax_arch_dsb_isb, .-__librehax_arch_dsb_isb",
    ".global __librehax_arch_read_control",
    ".type __librehax_arch_read_control,%function",
    ".thumb_func",
    "__librehax_arch_read_control:",
    "mrs r0, CONTROL",
    "bx lr",
    ".size __librehax_arch_read_control, .-__librehax_arch_read_control",
    ".global __librehax_arch_write_control",
    ".type __librehax_arch_write_control,%function",
    ".thumb_func",
    "__librehax_arch_write_control:",
    "msr CONTROL, r0",
    "isb sy",
    "bx lr",
    ".size __librehax_arch_write_control, .-__librehax_arch_write_control",
    ".global __librehax_arch_read_ipsr",
    ".type __librehax_arch_read_ipsr,%function",
    ".thumb_func",
    "__librehax_arch_read_ipsr:",
    "mrs r0, IPSR",
    "bx lr",
    ".size __librehax_arch_read_ipsr, .-__librehax_arch_read_ipsr",
    ".global __librehax_arch_spin_forever",
    ".type __librehax_arch_spin_forever,%function",
    ".thumb_func",
    "__librehax_arch_spin_forever:",
    "1:",
    "nop",
    "b 1b",
    ".size __librehax_arch_spin_forever, .-__librehax_arch_spin_forever",
    ".global __librehax_arch_call_thumb",
    ".type __librehax_arch_call_thumb,%function",
    ".thumb_func",
    "__librehax_arch_call_thumb:",
    "bx r0",
    ".size __librehax_arch_call_thumb, .-__librehax_arch_call_thumb",
);

extern "C" {
    fn __librehax_arch_dsb();
    fn __librehax_arch_dsb_isb();
    fn __librehax_arch_read_control() -> u32;
    fn __librehax_arch_write_control(value: u32);
    fn __librehax_arch_read_ipsr() -> u32;
    fn __librehax_arch_spin_forever() -> !;
    fn __librehax_arch_call_thumb(address: u32);
}

#[inline(always)]
pub(crate) unsafe fn dsb() {
    __librehax_arch_dsb();
}

#[inline(always)]
pub(crate) unsafe fn dsb_isb() {
    __librehax_arch_dsb_isb();
}

#[inline(always)]
pub(crate) fn read_control() -> u32 {
    unsafe { __librehax_arch_read_control() }
}

#[inline(always)]
pub(crate) unsafe fn write_control(value: u32) {
    __librehax_arch_write_control(value);
}

#[inline(always)]
pub(crate) fn read_ipsr() -> u32 {
    unsafe { __librehax_arch_read_ipsr() }
}

#[inline(always)]
pub(crate) unsafe fn spin_forever() -> ! {
    __librehax_arch_spin_forever()
}

#[inline(always)]
pub(crate) unsafe fn call_thumb(address: u32) {
    __librehax_arch_call_thumb(address);
}
