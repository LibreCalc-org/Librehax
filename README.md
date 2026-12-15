# Librehax

>[!WARNING]
>Wirehax was patched in Epsilon 26.4.2. If your calculator is on this or a higher version,
>check out the [NumCrack profile](https://github.com/NumCrack) for newer exploits.

Librehax is a privilege-escalation exploit for the NumWorks N0120 calculator
(STM32H725). It runs as an ordinary EADK userland app, escalates to privileged
Thread mode through an icache-aliasing attack, then programs the flash option
bytes to regress RDP from Level 1 to Level 0 and redirect the boot address to
the ST System Memory (ROM DFU). Once the device resets it boots into DFU mode,
allowing the owner to flash an alternative bootloader or firmware.

## How it works

### 1. Kernel signature scan

Epsilon runs user-installed apps in unprivileged Thread mode under a VM
sandbox. Librehax needs to find the kernel's SysTick handler so it can later
redirect control flow through it. At startup the app:

- Determines which external-flash slot (A: `0x9000_0000` or B: `0x9040_0000`)
  it was loaded from.
- Scans the first 64 KiB of that slot for a known 34-byte instruction
  signature of the Epsilon SysTick handler.
- Validates the match by locating the kernel's vector table (identified by its
  initial stack pointer `0x2403_f3f8`) and confirming the SysTick entry points
  to the handler it found.
- Saves both the original SysTick handler address and the adjacent vector entry
  (IRQ 0) for later restoration.

### 2. USB device setup

Librehax takes over the on-chip USB OTG HS controller (`0x4004_0000`) in
device-FS mode, presenting itself as a custom vendor-class USB device. It
performs a full core reset of the USB peripheral, configures endpoint 0 with
DMA, and handles standard enumeration (device/configuration/string
descriptors).

The device uses vendor-specific control transfers as its command protocol. A
host tool sends a two-step handshake:

1. **Callback request** (`bmRequestType=0xC0, bRequest=0x52`): The device
   replies with the address of a `privileged_probe` function embedded in the
   app's flash image. This address will be installed as a fake SysTick handler.
2. **Arm request** (`bmRequestType=0x40, bRequest=0x50`): Arms the trigger.
   From this point, endpoint 0's OUT DMA target is redirected from the setup
   buffer to the kernel's SysTick vector address (`0x2403_f43c`) in SRAM.

### 3. Icache aliasing

The STM32H7's Cortex-M7 has a 16 KiB, 4-way set-associative instruction
cache. Librehax exploits the fact that the kernel's SysTick handler in
external flash and the app's code in the same flash share cache sets that
alias modulo 16 KiB.

Before the trigger, `evict_systick_cache` forces the SysTick handler's cache
line out of the icache by executing `bx lr` stubs at three flash addresses
that map to the same cache set across all four ways. After eviction, the CPU
must re-fetch the SysTick handler from SRAM (where the vector table points)
on the next SysTick interrupt — but by then the DMA write has already
overwritten the vector entry.

The app embeds ~48 KiB of 32-byte-aligned `bx lr` stubs across three
16 KiB-aligned regions to guarantee full eviction regardless of where
the app is placed in flash.

### 4. DMA vector hijack

Once armed, the next USB SETUP packet arrival triggers the attack. The
endpoint 0 DMA controller is pointed at the kernel's SysTick vector in AXI
SRAM (`0x2403_f43c`). When the host sends a specially crafted SETUP packet,
the USB peripheral's DMA engine writes the 8-byte setup packet directly over
the SysTick vector entry, replacing the original handler address with the
address of `privileged_probe`.

After the DMA write, the data cache line covering the vector address is
evicted (by reading from eight D-cache ways in external flash), then the
instruction cache for the SysTick handler is evicted. The next SysTick
interrupt now dispatches to `privileged_probe` instead of the kernel handler.

### 5. Privilege escalation

`privileged_probe` executes in Handler mode (privileged) because it runs as
an interrupt handler. It:

1. Restores the original SysTick handler and adjacent vector entry.
2. Flushes the data cache line covering the vector (`DCCMVAC`).
3. Clears the `nPRIV` bit in the `CONTROL` register, promoting the thread to
   privileged mode.
4. Writes a proof value (`0xC0DE_CA11`) to a known memory location.
5. Returns to the interrupted thread, which is now privileged.

The main loop detects the proof value and proceeds to the recovery stage.

### 6. Recovery: SRAM boot and option-byte programming

With privileged Thread mode, the app stages a recovery plan:

- Validates that the device is on RDP Level 1 (not Level 0 or Level 2).
- Reads the current boot address configuration (`SYSCFG_UR2`/`UR3`).
- Writes a handoff plan (magic, old boot addresses, binary length) to `.bss`.
- Returns from `main()`, unwinding the VM sandbox.

A native post-VM bridge (`__librehax_post_vm_main`) detects the handoff
magic, disables interrupts and the MPU, then copies a self-contained recovery
image from flash into AXI SRAM at `0x2400_0000`. It redirects both
`BOOT_ADD0` and `BOOT_ADD1` to point to the SRAM image and triggers a
system reset (`AIRCR.SYSRESETREQ`).

The recovery image boots from SRAM as a bare-metal program. It:

1. Unlocks the flash controller (`FLASH_KEYR1`) and option-byte registers
   (`OPTKEYR`).
2. Programs `BOOT_PRG` to the ST ROM DFU address (`0x1FF0_1FF0`).
3. Programs `OPTSR_PRG` to set RDP to Level 0 (`0xAA`), triggering a full
   flash mass-erase as the security level regresses.
4. Clears Bank 1 write protection (`WPSN_PRG = 0xFF`).
5. Starts the option-byte programming sequence and waits for completion.
6. Verifies the result and displays either a success or diagnostic error
   screen.

After this the device is unlocked. Subsequent resets boot into the ST ROM DFU
bootloader, where alternative firmware can be flashed over USB DFU.

## Building

### Prerequisites

- Rust toolchain (the pinned version in `rust-toolchain.toml`)
- `arm-none-eabi-gcc` and `arm-none-eabi-objcopy`
- Node.js (for `nwlink`)

### Build

```
make build
```

This produces `docs/assets/librehax-n0120.nwa`, a NumWorks app archive that
can be sideloaded onto the calculator.

### Docs

The `docs/` directory is a VitePress site. To serve it locally:

```
cd docs
pnpm install
pnpm dev
```

## License & Legal Boundaries

See [LICENSE](LICENSE) and [LEGAL.md](LEGAL.md).
