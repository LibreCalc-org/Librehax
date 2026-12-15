<script setup>
import WebUsbFlasher from './components/WebUsbFlasher.vue'
</script>

# Librehax

## Flasher

Complete the steps below to flash the LibreCalc bootloader to your calculator.

::: warning ⚠️ Read before flashing
1. Flashing this bootloader modifies your calculator, may void its warranty, and can **leave it BRICKED** if you follow the steps wrongly, or flash bad/invalid firmware to the boot sector. Only proceed if you have experience with firmware flashing, device modification and recovery. Join our [Discord server](https://discord.gg/D8dKsYvVSR) if you need help or want to ask questions.
2. Librehax is only meant for version 26.4.0 and 26.4.1. If your calculator is on a lower version, consider
using [Slothax](https://slothax.andrei1010.dev/). If your calculator is on any higher version,
check out the [LibreCalc profile](https://github.com/LibreCalc-org/) for potential newer bootloader flashers.
:::

::: danger 🚫 Do NOT use NumWorks Recovery
Never flash your calculator with NumWorks' recovery tools at https://my.numworks.com/devices/rescue#/, during or after this process. Doing so will **permanently brick your device**, with no way to recover it. If something goes wrong or if you want to re-install NumWorks' official Epsilon bootloader, stop and ask for help on our [Discord server](https://discord.gg/D8dKsYvVSR) instead.
:::

<WebUsbFlasher />

## Troubleshooting

### Linux: the calculator doesn't show up in the connect dialog

Your user needs permission to access the device. Create
`/etc/udev/rules.d/50-numworks-calculator.rules` with:

```
SUBSYSTEM=="usb", ATTR{idVendor}=="0483", ATTR{idProduct}=="a291", TAG+="uaccess"
SUBSYSTEM=="usb", ATTR{idVendor}=="0483", ATTR{idProduct}=="df11", TAG+="uaccess"
SUBSYSTEM=="usb", ATTR{idVendor}=="0483", ATTR{idProduct}=="a51a", TAG+="uaccess"
```

Then reload the rules and plug the calculator in again:

```sh
sudo udevadm control --reload-rules && sudo udevadm trigger
```

### Windows: the calculator doesn't show up in the connect dialog

On Windows, the browser can only talk to the calculator if it uses the **WinUSB** driver. If your calculator doesn't appear when you click a connect button, or connecting fails, install WinUSB with [Zadig](https://zadig.akeo.ie/):

1. Download Zadig from [zadig.akeo.ie](https://zadig.akeo.ie/) and run it (no installation needed).
2. Plug in your calculator and put it in the mode the current step needs (for example, "DFU in FS Mode" for step 3, or "NumWorks Calculator" for steps 1, 2, 4 and 5).
3. In Zadig, open the **Options** menu and turn on **List All Devices**.
4. In the dropdown, select the calculator: **NumWorks Calculator** or **DFU in FS Mode**. Don't select any other device, because replacing the driver of something else (like your keyboard or mouse) can stop it from working.
5. Make sure the driver on the right of the green arrow is **WinUSB**, then click **Install Driver** (or **Replace Driver**).
6. Wait for it to finish, unplug and replug the calculator, then reload this page and try the step again.

The calculator shows up as a different USB device in each mode, so you may need to repeat this for both **NumWorks Calculator** and **DFU in FS Mode**.

### Black screen with a red LED, and the calculator isn't detected

A black screen with a red LED is normal right after the RESET in step 2. But if your calculator stays like this **and** it doesn't show up at all in Zadig (Windows) or in `lsusb` (Linux), your device is probably bricked. Don't try anything else: join our [Discord server](https://discord.gg/D8dKsYvVSR) and we'll help you recover it.
