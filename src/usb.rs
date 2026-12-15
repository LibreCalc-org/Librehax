use crate::arch;
use core::ptr;

extern "C" {
    fn eadk_timing_msleep(ms: u32);
    fn callback_icache_alias_0();
    fn callback_icache_alias_1();
    fn callback_icache_alias_2();
}

const BASE: usize = (0x4000usize | 0x0004) << 16;
const GAHBCFG: usize = BASE + 0x008;
const GUSBCFG: usize = BASE + 0x00c;
const GRSTCTL: usize = BASE + 0x010;
const GINTSTS: usize = BASE + 0x014;
const GINTMSK: usize = BASE + 0x018;
const GRXFSIZ: usize = BASE + 0x024;
const DIEPTXF0: usize = BASE + 0x028;
const GCCFG: usize = BASE + 0x038;
const DCFG: usize = BASE + 0x800;
const DCTL: usize = BASE + 0x804;
const DIEPMSK: usize = BASE + 0x810;
const DOEPMSK: usize = BASE + 0x814;
const DAINTMSK: usize = BASE + 0x81c;
const DIEPCTL0: usize = BASE + 0x900;
const DIEPINT0: usize = BASE + 0x908;
const DIEPTSIZ0: usize = BASE + 0x910;
const DIEPDMA0: usize = BASE + 0x914;
const DOEPCTL0: usize = BASE + 0xb00;
const DOEPINT0: usize = BASE + 0xb08;
const DOEPTSIZ0: usize = BASE + 0xb10;
const DOEPDMA0: usize = BASE + 0xb14;
const PCGCCTL: usize = BASE + 0xe00;

const KERNEL_SYSTICK_VECTOR: usize = 0x2403_f43c;

const SLOT_A_BASE: u32 = 0x9000_0000;
const SLOT_B_BASE: u32 = 0x9040_0000;
const SLOT_SIZE: u32 = 0x0040_0000;
const KERNEL_SCAN_SIZE: usize = 0x1_0000;
const KERNEL_INITIAL_STACK: u32 = 0x2403_f3f8;

const SYSTICK_SIGNATURE: [u8; 34] = [
    0x68, 0x46, 0x20, 0xf0, 0x07, 0x01, 0x8d, 0x46,
    0x11, 0xb5, 0x06, 0x4c, 0xd4, 0xe9, 0x00, 0x23,
    0x50, 0x1c, 0x43, 0xf1, 0x00, 0x01, 0xc4, 0xe9,
    0x00, 0x01, 0xbd, 0xe8, 0x11, 0x40, 0x85, 0x46,
    0x70, 0x47,
];

const SDIS: u32 = 1 << 1;
const EPENA: u32 = 1 << 31;
const CNAK: u32 = 1 << 26;
const EP_STALL: u32 = 1 << 21;
const XFRC: u32 = 1;
const STUP: u32 = 1 << 3;
const USBRST: u32 = 1 << 12;
const ENUMDNE: u32 = 1 << 13;
const CSRST: u32 = 1 << 0;
const RXFFLSH: u32 = 1 << 4;
const TXFFLSH: u32 = 1 << 5;
const AHBIDL: u32 = 1 << 31;

#[repr(C, align(32))]
pub struct Buffers {
    setup: [core::mem::MaybeUninit<u8>; 64],
    tx: [core::mem::MaybeUninit<u8>; 64],
}

impl Buffers {
    pub const fn new() -> Self {
        Self {
            setup: [core::mem::MaybeUninit::uninit(); 64],
            tx: [core::mem::MaybeUninit::uninit(); 64],
        }
    }
}

pub struct State {
    pub enumerated: bool,
    pub was_drawn_enumerated: bool,
    pub configuration: u8,
    pub vm: crate::vendor_vm::State,
}

pub const CALLBACK_PROOF: u32 = 0xc0de_ca11;
pub static mut PROOF_VALUE: u32 = u32::MAX;
pub static mut ORIGINAL_THREAD_CONTROL: u32 = 0;
static mut ORIGINAL_SYSTICK_HANDLER: u32 = 0;
static mut ORIGINAL_ADJACENT_HANDLER: u32 = 0;

core::arch::global_asm!(
    ".syntax unified",
    ".thumb",
    ".section .text.privileged_probe,\"ax\",%progbits",
    ".p2align 8",
    ".space 0x42, 0",
    ".global privileged_probe",
    ".type privileged_probe,%function",
    ".thumb_func",
    "privileged_probe:",
    "push {{r4, lr}}",
    "bl .Llibrehax_probe_native",
    "pop {{r4, lr}}",
    "bx lr",
    ".size privileged_probe, .-privileged_probe",
    ".section .text.icache_aliases,\"ax\",%progbits",
    ".p2align 5",
    ".Llibrehax_cache_base:",
    // Populate 32-byte-aligned `bx lr` stubs across three 16 KB ways so `evict_systick_cache`
    // can alias `KERNEL_SYSTICK_VECTOR` regardless of where the app is placed in flash.
    ".org .Llibrehax_cache_base + 0x0020, 0",
    ".rept 281",
    ".hword 0x4770",
    ".space 30, 0",
    ".endr",
    ".hword 0x4770",
    ".org .Llibrehax_cache_base + 0x235c, 0",
    ".global systick_icache_alias_0",
    ".type systick_icache_alias_0,%function",
    ".thumb_func",
    "systick_icache_alias_0:",
    "bx lr",
    ".size systick_icache_alias_0, .-systick_icache_alias_0",
    ".org .Llibrehax_cache_base + 0x2360, 0",
    ".rept 229",
    ".hword 0x4770",
    ".space 30, 0",
    ".endr",
    ".org .Llibrehax_cache_base + 0x4000, 0",
    ".global callback_icache_alias_0",
    ".type callback_icache_alias_0,%function",
    ".thumb_func",
    "callback_icache_alias_0:",
    "bx lr",
    ".size callback_icache_alias_0, .-callback_icache_alias_0",
    ".org .Llibrehax_cache_base + 0x4020, 0",
    ".rept 281",
    ".hword 0x4770",
    ".space 30, 0",
    ".endr",
    ".hword 0x4770",
    ".org .Llibrehax_cache_base + 0x635c, 0",
    ".global systick_icache_alias_1",
    ".type systick_icache_alias_1,%function",
    ".thumb_func",
    "systick_icache_alias_1:",
    "bx lr",
    ".size systick_icache_alias_1, .-systick_icache_alias_1",
    ".org .Llibrehax_cache_base + 0x6360, 0",
    ".rept 229",
    ".hword 0x4770",
    ".space 30, 0",
    ".endr",
    ".org .Llibrehax_cache_base + 0x8000, 0",
    ".global callback_icache_alias_1",
    ".type callback_icache_alias_1,%function",
    ".thumb_func",
    "callback_icache_alias_1:",
    "bx lr",
    ".size callback_icache_alias_1, .-callback_icache_alias_1",
    ".org .Llibrehax_cache_base + 0x8020, 0",
    ".rept 281",
    ".hword 0x4770",
    ".space 30, 0",
    ".endr",
    ".hword 0x4770",
    ".org .Llibrehax_cache_base + 0xa35c, 0",
    ".global systick_icache_alias_2",
    ".type systick_icache_alias_2,%function",
    ".thumb_func",
    "systick_icache_alias_2:",
    "bx lr",
    ".size systick_icache_alias_2, .-systick_icache_alias_2",
    ".org .Llibrehax_cache_base + 0xa360, 0",
    ".rept 229",
    ".hword 0x4770",
    ".space 30, 0",
    ".endr",
    ".org .Llibrehax_cache_base + 0xc000, 0",
    ".global callback_icache_alias_2",
    ".type callback_icache_alias_2,%function",
    ".thumb_func",
    "callback_icache_alias_2:",
    "bx lr",
    ".size callback_icache_alias_2, .-callback_icache_alias_2",
    // SysTick runs on Epsilon's 1 KiB kernel stack. Keep the interrupt handler native;
    // the VM validation runs later on the userland thread stack.
    ".p2align 2",
    ".thumb_func",
    ".Llibrehax_probe_native:",
    "ldr r0, ={original_handler}",
    "ldr r0, [r0]",
    "ldr r1, =0x2403f43c",
    "str r0, [r1]",
    "ldr r0, ={original_adjacent_handler}",
    "ldr r0, [r0]",
    "str r0, [r1, #4]",
    "ldr r2, =0xe000ef68",
    "str r1, [r2]",
    "dsb sy",
    "ldr r0, ={original_control}",
    "ldr r0, [r0]",
    "bic r0, r0, #1",
    "msr CONTROL, r0",
    "isb sy",
    "ldr r0, ={proof_value}",
    "movw r1, #0xca11",
    "movt r1, #0xc0de",
    "str r1, [r0]",
    "dsb sy",
    "bx lr",
    ".ltorg",
    ".global __librehax_probe_address",
    ".type __librehax_probe_address,%function",
    ".thumb_func",
    "__librehax_probe_address:",
    "ldr r0, =privileged_probe",
    "bic r0, r0, #1",
    "bx lr",
    ".ltorg",
    ".size __librehax_probe_address, .-__librehax_probe_address",
    ".global __librehax_cache_base_address",
    ".type __librehax_cache_base_address,%function",
    ".thumb_func",
    "__librehax_cache_base_address:",
    "ldr r0, =.Llibrehax_cache_base",
    "bic r0, r0, #1",
    "bx lr",
    ".ltorg",
    ".size __librehax_cache_base_address, .-__librehax_cache_base_address",
    ".global __librehax_find_word_pair",
    ".type __librehax_find_word_pair,%function",
    ".thumb_func",
    "__librehax_find_word_pair:",
    "push {{r4, r5}}",
    "uxth r4, r3",
    "lsrs r5, r3, #16",
    ".Llibrehax_word_pair_loop:",
    "cmp r1, r2",
    "bhi .Llibrehax_word_pair_absent",
    "ldrh r12, [r0, r1]",
    "cmp r12, r4",
    "bne .Llibrehax_word_pair_next",
    "add r12, r0, r1",
    "ldrh r12, [r12, #2]",
    "cmp r12, r5",
    "beq .Llibrehax_word_pair_found",
    ".Llibrehax_word_pair_next:",
    "adds r1, r1, #2",
    "b .Llibrehax_word_pair_loop",
    ".Llibrehax_word_pair_found:",
    "mov r0, r1",
    "pop {{r4, r5}}",
    "bx lr",
    ".Llibrehax_word_pair_absent:",
    "movs r0, #0",
    "mvns r0, r0",
    "pop {{r4, r5}}",
    "bx lr",
    ".size __librehax_find_word_pair, .-__librehax_find_word_pair",
    original_handler = sym ORIGINAL_SYSTICK_HANDLER,
    original_adjacent_handler = sym ORIGINAL_ADJACENT_HANDLER,
    original_control = sym ORIGINAL_THREAD_CONTROL,
    proof_value = sym PROOF_VALUE,
);

extern "C" {
    fn __librehax_probe_address() -> u32;
    fn __librehax_cache_base_address() -> u32;
    fn __librehax_find_word_pair(base: u32, start: u32, limit: u32, pattern: u32) -> u32;
}


unsafe fn read(address: usize) -> u32 {
    ptr::read_volatile(address as *const u32)
}

unsafe fn write(address: usize, value: u32) {
    ptr::write_volatile(address as *mut u32, value);
}

unsafe fn barrier() {
    arch::dsb_isb();
}

#[inline(always)]
unsafe fn evict_dcache_line(addr: usize) {
    let set_offset = addr & 0x1fe0;
    for way in 0..8 {
        let _ = ptr::read_volatile((SLOT_A_BASE as usize + set_offset + (way << 13)) as *const u32);
    }
    arch::dsb();
}

unsafe fn wait_set(address: usize, mask: u32, limit: u32) -> bool {
    for _ in 0..limit {
        if read(address) & mask == mask {
            return true;
        }
    }
    false
}

unsafe fn wait_clear(address: usize, mask: u32, limit: u32) -> bool {
    for _ in 0..limit {
        if read(address) & mask == 0 {
            return true;
        }
    }
    false
}

#[inline(never)]
unsafe fn matches_systick_signature(
    image: *const u8,
    signature: *const u8,
    offset: usize,
    length: usize,
) -> u32 {
    let mut index = 0;
    while index < length {
        if ptr::read_volatile(image.add(offset + index))
            != ptr::read_volatile(signature.add(index))
        {
            return 0;
        }
        index += 1;
    }
    1
}

#[inline(never)]
unsafe fn find_systick_signature(slot_base: u32) -> u32 {
    let image = slot_base as *const u8;
    let signature = SYSTICK_SIGNATURE.as_ptr();
    let prefix: u32 = 0xf020_4668;
    let mut signature_match = 0;
    let limit = (KERNEL_SCAN_SIZE - SYSTICK_SIGNATURE.len()) as u32;
    let mut offset = 0;
    loop {
        offset = __librehax_find_word_pair(slot_base, offset, limit, prefix);
        if offset == u32::MAX {
            break;
        }
        if matches_systick_signature(
            image,
            signature,
            offset as usize,
            SYSTICK_SIGNATURE.len(),
        ) != 0
        {
            if signature_match != 0 {
                return 0;
            }
            signature_match = (slot_base + offset) | 1;
        }
        offset += 2;
    }
    signature_match
}

#[inline(never)]
unsafe fn check_vector_candidate(
    words: *const u32,
    offset: usize,
    slot_base: u32,
    handler: u32,
) -> u32 {
    if ptr::read_volatile(words.add(offset)) != KERNEL_INITIAL_STACK
        || ptr::read_volatile(words.add(offset + 15)) != handler
    {
        return 0;
    }
    for index in [1usize, 3, 11, 14, 15] {
        let address = ptr::read_volatile(words.add(offset + index));
        if address & 1 == 0 {
            return 2;
        }
        let code_address = address & !1;
        if code_address < slot_base {
            return 2;
        }
        if code_address >= slot_base + KERNEL_SCAN_SIZE as u32 {
            return 2;
        }
    }
    1
}

#[inline(never)]
unsafe fn find_vector_handler(slot_base: u32, handler: u32) -> u32 {
    let words = slot_base as *const u32;
    let mut vector_match = 0;
    let mut adjacent_handler = 0;
    let mut start = 0;
    let limit = (KERNEL_SCAN_SIZE - 17 * 4) as u32;
    loop {
        let offset = __librehax_find_word_pair(slot_base, start, limit, KERNEL_INITIAL_STACK);
        if offset == u32::MAX {
            break;
        }
        if offset & 3 == 0 {
            match check_vector_candidate(words, (offset / 4) as usize, slot_base, handler) {
                0 => {}
                1 if vector_match == 0 => {
                    vector_match = 1;
                    // The second DMA word overwrites IRQ0; kernel RAM is protected here.
                    adjacent_handler = ptr::read_volatile(words.add((offset / 4) as usize + 16));
                }
                _ => return 0,
            }
        }
        start = offset + 2;
    }
    if vector_match != 0 {
        ptr::write_volatile(
            ptr::addr_of_mut!(ORIGINAL_ADJACENT_HANDLER),
            adjacent_handler,
        );
    }
    vector_match
}

#[inline(never)]
unsafe fn find_original_systick_handler() -> u32 {
    let app_address = __librehax_probe_address();
    let slot_base = if (SLOT_A_BASE..SLOT_A_BASE + SLOT_SIZE).contains(&app_address) {
        SLOT_A_BASE
    } else if (SLOT_B_BASE..SLOT_B_BASE + SLOT_SIZE).contains(&app_address) {
        SLOT_B_BASE
    } else {
        return 1;
    };
    let handler = find_systick_signature(slot_base);
    if handler == 0 {
        return 2;
    }
    if find_vector_handler(slot_base, handler) == 0 {
        return 3;
    }
    handler
}

pub unsafe fn evict_systick_cache() {
    arch::dsb_isb();
    let base = __librehax_cache_base_address() as usize;
    let target_set = KERNEL_SYSTICK_VECTOR & 0x3fe0;
    let offset = (target_set.wrapping_sub(base & 0x3fe0)) & 0x3fe0;
    if offset != 0 {
        for way in 0..3usize {
            // Keep the computed branch out of LLVM IR's VM callee table.
            arch::call_thumb((base + offset + (way << 14)) as u32 | 1);
        }
    }
    callback_icache_alias_0();
    callback_icache_alias_1();
    callback_icache_alias_2();
    arch::dsb_isb();
}

#[inline(never)]
pub unsafe fn start(buffers: &mut Buffers) -> u32 {
    let original_handler = find_original_systick_handler();
    if original_handler <= 3 {
        return 10 + original_handler;
    }
    ptr::write_volatile(
        ptr::addr_of_mut!(ORIGINAL_SYSTICK_HANDLER),
        original_handler,
    );
    if reset_controller() == 0 || configure_controller(buffers) == 0 {
        return 1;
    }
    0
}

#[inline(never)]
unsafe fn reset_controller() -> u32 {
    write(DCTL, read(DCTL) | SDIS);
    eadk_timing_msleep(100);
    write(PCGCCTL, 0);
    if !wait_set(GRSTCTL, AHBIDL, 1_000_000) {
        return 0;
    }
    write(GRSTCTL, CSRST);
    if !wait_clear(GRSTCTL, CSRST, 1_000_000) || !wait_set(GRSTCTL, AHBIDL, 1_000_000) {
        return 0;
    }
    eadk_timing_msleep(5);
    1
}

#[inline(never)]
unsafe fn configure_controller(buffers: &mut Buffers) -> u32 {
    let mut usb_config = read(GUSBCFG) | (1 << 6) | (1 << 30);
    usb_config = (usb_config & !(0xf << 10)) | (6 << 10);
    write(GUSBCFG, usb_config);
    write(DCTL, read(DCTL) | SDIS);
    write(GCCFG, read(GCCFG) | (1 << 16) | (1 << 21));

    // Enable buffer DMA and mask interrupts before configuring endpoints and reconnecting.
    write(GAHBCFG, (read(GAHBCFG) & !1) | (1 << 5));
    write(GINTMSK, 0);
    write(DCFG, 3); // Full speed using the internal FS PHY, address zero.
    write(GRXFSIZ, 128);
    write(DIEPTXF0, (128 << 16) | 16);
    write(GRSTCTL, (0x10 << 6) | TXFFLSH | RXFFLSH);
    if !wait_clear(GRSTCTL, TXFFLSH | RXFFLSH, 1_000_000) {
        return 0;
    }
    write(DIEPMSK, XFRC);
    write(DOEPMSK, XFRC | STUP);
    write(DAINTMSK, (1 << 16) | 1);
    write(DIEPCTL0, 0);
    write(DOEPCTL0, 0);
    write(GINTSTS, 0xFFFF_FFFF);
    write(DIEPINT0, 0xFFFF_FFFF);
    write(DOEPINT0, 0xFFFF_FFFF);
    arm_out(buffers, false);
    barrier();
    write(DCTL, read(DCTL) & !SDIS);
    1
}

#[inline(never)]
unsafe fn arm_out(buffers: &mut Buffers, kernel_vector: bool) {
    let address = if kernel_vector {
        KERNEL_SYSTICK_VECTOR as u32
    } else {
        let addr = buffers.setup.as_mut_ptr().cast::<u32>() as usize;
        evict_dcache_line(addr);
        evict_dcache_line(addr + 32);
        addr as u32
    };
    write(DOEPDMA0, address);
    // Accept three SETUP packets; XFRSIZ also permits the EP0 status OUT packet.
    write(DOEPTSIZ0, (3 << 29) | (1 << 19) | 64);
    write(DOEPCTL0, 64 | EPENA | CNAK);
    barrier();
}

unsafe fn start_in(buffers: &mut Buffers, length: usize) {
    let tx = buffers.tx.as_mut_ptr().cast::<u8>();
    evict_dcache_line(tx as usize);
    evict_dcache_line(tx as usize + 32);
    write(DIEPDMA0, tx as usize as u32);
    write(DIEPTSIZ0, (1 << 19) | length as u32);
    write(DIEPCTL0, 64 | EPENA | CNAK);
    barrier();
}

unsafe fn send_in(buffers: &mut Buffers, data: &[u8]) {
    let tx = buffers.tx.as_mut_ptr().cast::<u8>();
    let mut index = 0;
    while index < data.len() {
        ptr::write_volatile(tx.add(index), *data.get_unchecked(index));
        index += 1;
    }
    start_in(buffers, data.len());
}

unsafe fn send_status(buffers: &mut Buffers) {
    write(DIEPDMA0, buffers.tx.as_mut_ptr() as usize as u32);
    write(DIEPTSIZ0, 1 << 19);
    write(DIEPCTL0, 64 | EPENA | CNAK);
    barrier();
}

#[inline(never)]
unsafe fn get_descriptor(kind: u8, index: u8, out: *mut u8) -> usize {
    const DEV_DESC: [u8; 18] = [
        18, 1, 0x00, 0x02, 0, 0, 0, 64, 0x83, 0x04, 0x91, 0xa2, 0x00, 0x01, 1, 2, 3, 1,
    ];
    const CFG_DESC: [u8; 18] = [
        9, 2, 18, 0, 1, 1, 0, 0x80, 50, 9, 4, 0, 0, 0, 0xff, 0, 0, 0,
    ];
    const STR0_DESC: [u8; 4] = [4, 3, 9, 4];
    const STR1_DESC: [u8; 18] = [
        18, 3, b'N', 0, b'u', 0, b'm', 0, b'W', 0, b'o', 0, b'r', 0, b'k', 0, b's', 0,
    ];
    const STR2_DESC: [u8; 40] = [
        40, 3, b'N', 0, b'u', 0, b'm', 0, b'W', 0, b'o', 0, b'r', 0, b'k', 0, b's', 0, b' ', 0,
        b'C', 0, b'a', 0, b'l', 0, b'c', 0, b'u', 0, b'l', 0, b'a', 0, b't', 0, b'o', 0, b'r', 0,
    ];
    const STR3_DESC: [u8; 34] = [
        34, 3,
        b'k', 0, b'9', 0, b'P', 0, b'm', 0, b'X', 0, b'2', 0, b'v', 0, b'Q', 0,
        b'7', 0, b'n', 0, b'R', 0, b'4', 0, b'w', 0, b'L', 0, b'8', 0, b'z', 0,
    ];
    let descriptor: &[u8] = if kind == 1 && index == 0 {
        &DEV_DESC
    } else if kind == 2 && index == 0 {
        &CFG_DESC
    } else if kind == 3 && index == 0 {
        &STR0_DESC
    } else if kind == 3 && index == 1 {
        &STR1_DESC
    } else if kind == 3 && index == 2 {
        &STR2_DESC
    } else if kind == 3 && index == 3 {
        &STR3_DESC
    } else {
        return 0;
    };
    let mut index = 0;
    while index < descriptor.len() {
        ptr::write_volatile(out.add(index), *descriptor.get_unchecked(index));
        index += 1;
    }
    descriptor.len()
}

#[inline(never)]
unsafe fn process_setup(buffers: &mut Buffers, state: &mut State) {
    let setup = buffers.setup.as_ptr().cast::<u32>();
    evict_dcache_line(setup as usize);
    evict_dcache_line(setup as usize + 32);
    let first = ptr::read_volatile(setup);
    let second = ptr::read_volatile(setup.add(1));
    let request_type = first as u8;
    let request = (first >> 8) as u8;
    let value = (first >> 16) as u16;
    let index = second as u16;
    let length = (second >> 16) as usize;
    let direction_in = request_type & 0x80 != 0;
    let request_class = (request_type >> 5) & 3;
    let action = crate::vendor_vm::action(
        0,
        request_type,
        request,
        value,
        index,
        length,
        &mut state.vm,
    );

    if action == crate::vendor_vm::ACTION_CALLBACK {
        let callback = __librehax_probe_address() | 1;
        arm_out(buffers, false);
        send_in(buffers, &callback.to_le_bytes());
        return;
    }

    if action == crate::vendor_vm::ACTION_ARM {
        arm_out(buffers, true);
        send_status(buffers);
        return;
    }

    if direction_in && request_class == 0 {
        match request {
            6 => {
                let out = buffers.tx.as_mut_ptr() as *mut u8;
                let size = get_descriptor((value >> 8) as u8, value as u8, out);
                if size != 0 {
                    let count = core::cmp::min(size, core::cmp::min(length, 64));
                    arm_out(buffers, state.vm.armed != 0);
                    start_in(buffers, count);
                    return;
                }
            }
            0 => {
                arm_out(buffers, state.vm.armed != 0);
                send_in(buffers, &[0, 0]);
                return;
            }
            8 => {
                arm_out(buffers, state.vm.armed != 0);
                send_in(buffers, &[state.configuration, 0][..1]);
                return;
            }
            10 => {
                arm_out(buffers, state.vm.armed != 0);
                send_in(buffers, &[0]);
                return;
            }
            _ => {}
        }
    }

    if !direction_in && request_class == 0 && length == 0 {
        match request {
            5 => {
                let dcfg = read(DCFG);
                write(DCFG, (dcfg & !(0x7f << 4)) | (((value as u32) & 0x7f) << 4));
            }
            9 => state.configuration = value as u8,
            1 | 3 | 11 => {}
            _ => {}
        }
        arm_out(buffers, state.vm.armed != 0);
        send_status(buffers);
        return;
    }

    arm_out(buffers, state.vm.armed != 0);
    write(DIEPCTL0, read(DIEPCTL0) | EP_STALL);
    write(DOEPCTL0, read(DOEPCTL0) | EP_STALL);
}

pub unsafe fn poll(buffers: &mut Buffers, state: &mut State) {
    let global = read(GINTSTS);
    if global & USBRST != 0 {
        write(GINTSTS, USBRST);
        write(DCFG, read(DCFG) & !(0x7f << 4));
        state.enumerated = false;
        crate::vendor_vm::action(1, 0, 0, 0, 0, 0, &mut state.vm);
        state.configuration = 0;
        arm_out(buffers, false);
    }
    if global & ENUMDNE != 0 {
        write(GINTSTS, ENUMDNE);
        state.enumerated = true;
        if read(DOEPCTL0) & EPENA == 0 {
            arm_out(buffers, state.vm.armed != 0);
        }
    }

    let out_interrupt = read(DOEPINT0);
    if out_interrupt & STUP != 0 {
        write(DOEPINT0, out_interrupt & (STUP | XFRC));
        let result = crate::vendor_vm::action(2, 0, 0, 0, 0, 0, &mut state.vm);
        if result == 7 {
            evict_dcache_line(KERNEL_SYSTICK_VECTOR);
            evict_systick_cache();
            arm_out(buffers, false);
            // The vector trigger has no data stage, so its status packet is IN.
            send_status(buffers);
        } else {
            process_setup(buffers, state);
        }
    } else if out_interrupt & XFRC != 0 {
        write(DOEPINT0, XFRC);
        arm_out(buffers, state.vm.armed != 0);
    }

    let in_interrupt = read(DIEPINT0);
    if in_interrupt & XFRC != 0 {
        write(DIEPINT0, XFRC);
    }
}
