#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(target_arch = "arm")]
mod arch;
mod eadk;
#[cfg(target_arch = "arm")]
mod recovery;
#[cfg(target_arch = "arm")]
mod ui;
#[cfg(target_arch = "arm")]
mod usb;
mod vendor_vm;

#[cfg(target_arch = "arm")]
#[used]
#[link_section = ".rodata.eadk_app_name"]
static EADK_APP_NAME: [u8; 11] = *b"Librehax\0\0\0";

#[cfg(target_arch = "arm")]
#[used]
#[link_section = ".rodata.eadk_api_level"]
static EADK_APP_API_LEVEL: u32 = 0;

#[cfg(target_arch = "arm")]
#[used]
#[link_section = ".rodata.eadk_app_icon"]
static EADK_APP_ICON: [u8; include_bytes!("../target/icon.nwi").len()] =
    *include_bytes!("../target/icon.nwi");

#[cfg(target_arch = "arm")]
extern "C" {
    fn __librehax_post_vm_main();
}

#[cfg(target_arch = "arm")]
#[inline(never)]
fn initialize_screen() -> u32 {
    ui::draw_header(b"LIBREHAX\0", b"N0120\0");

    let original_control = arch::read_control();
    unsafe {
        core::ptr::write_volatile(
            core::ptr::addr_of_mut!(usb::ORIGINAL_THREAD_CONTROL),
            original_control,
        );
    }
    original_control
}

#[cfg(target_arch = "arm")]
#[inline(never)]
fn draw_usb_prompt() {
    ui::draw_card();
    ui::draw_text(
        28,
        55,
        b"USB Setup\0",
        ui::UI_FONT_TITLE,
        ui::COL_TEXT,
        ui::COL_SURFACE,
    );
    unsafe { usb::evict_systick_cache() };
}

#[cfg(target_arch = "arm")]
#[inline(never)]
fn initialize_usb(buffers: &mut usb::Buffers) {
    let reason = unsafe { usb::start(buffers) };
    if reason != 0 {
        ui::show_error(
            b"Init failed\0",
            b"USB initialization failed.\0",
            b"Restart the app.\0",
        );
        let message: &[u8] = match reason {
            1 => b"E1\0",
            11 => b"E11\0",
            12 => b"E12\0",
            13 => b"E13\0",
            _ => b"E? USB init\0",
        };
        ui::draw_text(28, 166, message, ui::UI_FONT_SMALL, ui::COL_RED, ui::COL_SURFACE);
        unsafe { arch::spin_forever() };
    }
    ui::draw_text(
        28,
        84,
        b"Waiting for USB...\0",
        ui::UI_FONT_BODY,
        ui::COL_SECONDARY,
        ui::COL_SURFACE,
    );
}

#[cfg(target_arch = "arm")]
#[inline(never)]
fn handle_recovery_trigger(original_control: u32) {
    let control = arch::read_control();
    if control & 1 != 0 {
        ui::show_error(b"P-Error\0", b"Tell a Librehax dev\0", b"\0");
    } else {
        let err = unsafe { recovery::launch_sram_recovery() };
        if err == 0 {
            return;
        }
        unsafe { arch::write_control(original_control) };
        if err == -3 {
            ui::show_error(
                b"Unsupported state\0",
                b"Your device is not on RDP 1.\0",
                b"Recovery stopped.\0",
            );
        } else {
            ui::show_error(
                b"S-Error\0",
                b"Tell a Librehax dev\0",
                b"Recovery stopped.\0",
            );
        }
    }
    unsafe { arch::spin_forever() }
}

#[cfg(target_arch = "arm")]
#[inline(never)]
fn run_usb_loop(buffers: &mut usb::Buffers, state: &mut usb::State, original_control: u32) {
    loop {
        unsafe { usb::poll(buffers, state) };
        if state.configuration != 0 && !state.was_drawn_enumerated {
            eadk::display::fill_rect(28, 84, 264, 24, ui::COL_SURFACE);
            ui::draw_text(
                28,
                84,
                b"Connected\0",
                ui::UI_FONT_BODY,
                ui::COL_GREEN,
                ui::COL_SURFACE,
            );
            state.was_drawn_enumerated = true;
        }
        let proof = unsafe { core::ptr::read_volatile(core::ptr::addr_of!(usb::PROOF_VALUE)) };
        if proof == usb::CALLBACK_PROOF {
            handle_recovery_trigger(original_control);
            return;
        }
    }
}

#[cfg(target_arch = "arm")]
#[no_mangle]
pub fn main() {
    let original_control = initialize_screen();
    draw_usb_prompt();
    let mut buffers = usb::Buffers::new();
    let mut state = unsafe { core::mem::MaybeUninit::<usb::State>::zeroed().assume_init() };
    initialize_usb(&mut buffers);
    run_usb_loop(&mut buffers, &mut state, original_control);
    unsafe { __librehax_post_vm_main() };
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
