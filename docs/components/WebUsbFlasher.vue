<template>
  <div class="flasher">
    <div v-if="!usbSupported" class="banner">
      <img class="banner-icon" :src="iconUrl" alt="" aria-hidden="true" />
      <div class="banner-body">
        <strong>This tool needs a Chromium browser.</strong>
        <span>Flashing uses WebUSB, which is only available in Chrome, Edge, or Opera. Firefox and Safari do not support WebUSB, so please reopen this page in one of the supported browsers.</span>
      </div>
    </div>

    <div
      class="card"
      :class="{ active: activeStep === 1, done: step1done && step1.percent >= 100, locked: !usbSupported }"
    >
      <div class="card-head">
        <span class="badge">
          <span v-if="step1done && step1.percent >= 100" class="check" aria-hidden="true">&#10003;</span>
          <span v-else>1</span>
        </span>
        <h3>Install Librehax App</h3>
        <span v-if="step1done && step1.percent >= 100" class="status-pill">Done</span>
      </div>
      <div class="row">
        <button :disabled="busy || !usbSupported" @click="runStep1">Connect &amp; Install</button>
      </div>
      <p class="note">Connect to "NumWorks Calculator".</p>
      <p class="desc">This installs the Librehax app. After the app is installed, open it on your calculator.</p>
      <div v-if="step1.visible" class="progress-block">
        <div class="progress-track">
          <div class="progress-fill" :style="{ width: step1.percent + '%' }"></div>
        </div>
        <div class="progress-label">{{ step1.label }} ({{ step1.percent }}%)</div>
      </div>
    </div>

    <div
      class="card"
      :class="{ active: activeStep === 2, done: step2done, locked: !usbSupported }"
    >
      <div class="card-head">
        <span class="badge">
          <span v-if="step2done" class="check" aria-hidden="true">&#10003;</span>
          <span v-else>2</span>
        </span>
        <h3>Activate Librehax</h3>
        <span v-if="step2done && step2.percent >= 100" class="status-pill">Done</span>
      </div>
      <div class="row">
        <button :disabled="busy || !usbSupported" @click="runStep2">Connect &amp; Activate</button>
      </div>
      <p class="note">Connect to "NumWorks Calculator".</p>
      <p class="desc">
      This tells the app it can safely start recovery of your device.
      When the screen says "Device ready", press the back RESET and continue step 3.
      After the RESET, the screen is supposed to stay black with a red LED, so don't worry if that happens.
      </p>
      <div v-if="step2.visible" class="progress-block">
        <div class="progress-track">
          <div class="progress-fill" :style="{ width: step2.percent + '%' }"></div>
        </div>
        <div class="progress-label">{{ step2.label }} ({{ step2.percent }}%)</div>
      </div>
    </div>

    <div
      class="card"
      :class="{ active: activeStep === 3, locked: !usbSupported }"
    >
      <div class="card-head">
        <span class="badge">3</span>
        <h3>Flash LibreCalc</h3>
      </div>
      <div class="row">
        <a class="button-link" href="https://librecalc.nl/flasher/firmware" target="_blank" rel="noopener">Open the LibreCalc Web Flasher</a>
      </div>
      <p class="note">Continue there from step 1, "Flash the bootloader", and connect to "DFU in FS Mode".</p>
      <p class="desc">The LibreCalc Web Flasher installs the LibreCalc bootloader and OS, and optionally a second firmware in slot B.</p>
    </div>

    <pre v-if="hasError" ref="logEl" class="log">{{ logText }}</pre>

  </div>
</template>

<script setup>
import { ref, computed, nextTick, onMounted } from 'vue'
import { withBase } from 'vitepress'
import { loadNwlink } from '../lib/nwlink-browser.js'
import nwaAssetUrl from '../assets/librehax-n0120.nwa?url'

const iconUrl = withBase('/icon.png')

const usbSupported = ref(true)

onMounted(() => {
  usbSupported.value = 'usb' in navigator
})

const NWA_VID = 0x0483
const NWA_PID = 0xA291

const busy = ref(false)
const hasError = ref(false)
const logText = ref('')
const logEl = ref(null)
const step1 = ref({ visible: false, percent: 0, label: '' })
const step2 = ref({ visible: false, percent: 0, label: '' })

const step1done = ref(false)
const step2done = ref(false)

const activeStep = computed(() => {
  if (!(step1done.value && step1.value.percent >= 100)) return 1
  if (!step2done.value) return 2
  return 3
})

function log(msg) {
  logText.value += msg + '\n'
  nextTick(() => {
    if (logEl.value) logEl.value.scrollTop = logEl.value.scrollHeight
  })
}

function hex(n, width = 2) {
  return '0x' + (n >>> 0).toString(16).toUpperCase().padStart(width, '0')
}

async function fetchAsset(path) {
  const res = await fetch(path)
  if (!res.ok) throw new Error(`Failed to fetch ${path}: HTTP ${res.status}`)
  return new Uint8Array(await res.arrayBuffer())
}

async function flashNwa() {
  step1.value = { visible: true, percent: 0, label: 'Linking...' }
  const nwaBytes = await fetchAsset(nwaAssetUrl)
  log(`Linking & installing librehax-n0120.nwa (${nwaBytes.length} bytes)...`)

  const { App, AppBundle, CalculatorBulk } = loadNwlink()
  const app = new App(nwaBytes)
  await app.refreshSizeAndNeedOfExternalData()
  if (app.needsExternalData) {
    throw new Error('This NWA requires external data')
  }

  const bundle = new AppBundle()
  bundle.push(app)

  const bulk = new CalculatorBulk()
  const calc = await bulk.singleConnectAndExtractInfos(true)

  const fw = calc.infos.firmware
  const layout = {
    flashStart: fw.externalAppsFlashStart,
    flashLength: fw.externalAppsFlashEnd - fw.externalAppsFlashStart,
    ramStart: fw.externalAppsRamStart,
    ramLength: fw.externalAppsRamEnd - fw.externalAppsRamStart,
    trampolineStart: fw.trampolineAddress,
  }
  const bin = await bundle.flatBin(layout)

  step1.value = { visible: true, percent: 0, label: 'Erasing flash...' }
  await calc.process(async (c) => {
    await c.downloadFlash(
      layout.flashStart,
      bin,
      (p) => {
        step1.value = {
          visible: true,
          percent: Math.round(p * 20),
          label: 'Erasing flash...',
        }
      },
      (p) => {
        step1.value = {
          visible: true,
          percent: Math.min(99, 20 + Math.round(p * 79)),
          label: 'Installing...',
        }
      }
    )
    try {
      await calc.dfu.leave(layout.flashStart)
    } catch { }
  })

  step1.value = { visible: true, percent: 100, label: 'Done.' }
  log('NWA installed. Open Librehax on the calculator, then run Step 2.')
}

function decodeRequestType(bmRequestType) {
  const dirIn = (bmRequestType & 0x80) !== 0
  const typeCode = (bmRequestType >> 5) & 0x03
  const recipientCode = bmRequestType & 0x1F
  const types = ['standard', 'class', 'vendor', null]
  const recipients = ['device', 'interface', 'endpoint', 'other']
  const requestType = types[typeCode]
  const recipient = recipients[recipientCode] ?? null
  if (!requestType || !recipient) {
    throw new Error(
      `bmRequestType ${hex(bmRequestType)} cannot be represented in WebUSB (type=${typeCode}, recipient=${recipientCode}).`
    )
  }
  return { dirIn, requestType, recipient }
}

async function activateLibrehax() {
  step2.value = { visible: true, percent: 0, label: 'Linking...' }
  const device = await navigator.usb.requestDevice({
    filters: [{ vendorId: NWA_VID, productId: NWA_PID }],
  })
  await device.open()
  try {
    if (device.configuration === null) {
      await device.selectConfiguration(1)
    }
    await device.claimInterface(0)

    step2.value = { visible: true, percent: 25, label: 'Requesting callback...' }
    const callbackRes = await device.controlTransferIn(
      { requestType: 'vendor', recipient: 'device', request: 0x52, value: 0, index: 0 },
      4
    )
    if (callbackRes.status !== 'ok' || !callbackRes.data || callbackRes.data.byteLength !== 4) {
      throw new Error(`Callback read failed: status=${callbackRes.status} len=${callbackRes.data?.byteLength ?? 0}`)
    }
    const callback = (callbackRes.data.getUint32(0, true) | 1) >>> 0

    step2.value = { visible: true, percent: 50, label: 'Arming...' }
    const rawRequestType = callback & 0xFF
    const armRes = await device.controlTransferOut({
      requestType: 'vendor',
      recipient: 'device',
      request: 0x50,
      value: rawRequestType,
      index: 0,
    })
    if (armRes.status !== 'ok') {
      throw new Error(`Arm transfer failed: ${armRes.status}`)
    }

    step2.value = { visible: true, percent: 75, label: 'Triggering...' }
    const request = (callback >>> 8) & 0xFF
    const value = (callback >>> 16) & 0xFFFF
    const decoded = decodeRequestType(rawRequestType)
    const setup = {
      requestType: decoded.requestType,
      recipient: decoded.recipient,
      request,
      value,
      index: 0,
    }
    try {
      if (decoded.dirIn) {
        await device.controlTransferIn(setup, 0)
      } else {
        await device.controlTransferOut(setup)
      }
    } catch (err) {
      log(`Trigger transfer ended (${err.message})`)
    }

    step2.value = { visible: true, percent: 100, label: 'Done.' }
    log('Librehax activated. Wait for recovery screen, then run Step 3.')
  } finally {
    try { await device.close() } catch {}
  }
}

async function runStep(fn, stepRef, doneRef) {
  if (busy.value) return
  busy.value = true
  hasError.value = false
  logText.value = ''
  doneRef.value = false
  stepRef.value = { visible: false, percent: 0, label: '' }

  try {
    await fn()
    if (stepRef.value.percent >= 100) {
      doneRef.value = true
    }
  } catch (err) {
    if (err?.name === 'NotFoundError') {
      stepRef.value = { visible: false, percent: 0, label: '' }
      return
    }
    hasError.value = true
    log(`Error: ${err?.message || err}`)
  } finally {
    busy.value = false
  }
}

const runStep1 = () => runStep(flashNwa, step1, step1done)
const runStep2 = () => runStep(activateLibrehax, step2, step2done)
</script>

<style scoped>
.flasher { margin-top: 1rem; }

/* Browser-support banner */
.banner {
  display: flex;
  gap: 0.85rem;
  align-items: flex-start;
  background: var(--vp-c-bg-soft);
  border: 1px solid var(--vp-c-brand-2);
  border-left: 4px solid var(--vp-c-brand-1);
  border-radius: 10px;
  padding: 0.9rem 1.1rem;
  margin: 1rem 0 1.25rem;
}
.banner-icon { width: 28px; height: 28px; flex: 0 0 auto; }
.banner-body { display: flex; flex-direction: column; gap: 0.25rem; }
.banner-body strong { font-size: 0.95rem; }
.banner-body span { font-size: 0.85rem; color: var(--vp-c-text-2); line-height: 1.5; }

/* Step cards */
.card {
  position: relative;
  background: var(--vp-c-bg-soft);
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
  padding: 1rem 1.25rem;
  margin: 0.9rem 0;
  transition: border-color 0.2s ease, box-shadow 0.2s ease, opacity 0.2s ease, transform 0.2s ease;
}
.card.active {
  border-color: var(--vp-c-brand-1);
  box-shadow: 0 0 0 1px var(--vp-c-brand-1), 0 6px 20px -12px var(--vp-c-brand-1);
}
.card.done {
  opacity: 0.72;
}
.card.done.active { opacity: 1; }
.card.locked {
  opacity: 0.55;
}

.card-head {
  display: flex;
  align-items: center;
  gap: 0.7rem;
  margin-bottom: 0.85rem;
}
.card-head h3 { margin: 0; font-size: 1.05rem; flex: 1; }

/* Step number / checkmark badge */
.badge {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  flex: 0 0 auto;
  border-radius: 50%;
  font-size: 0.9rem;
  font-weight: 700;
  background: var(--vp-c-bg);
  border: 1px solid var(--vp-c-divider);
  color: var(--vp-c-text-2);
  transition: background 0.2s ease, color 0.2s ease, border-color 0.2s ease;
}
.card.active .badge {
  background: var(--vp-c-brand-1);
  border-color: var(--vp-c-brand-1);
  color: #fff;
}
.card.done .badge {
  background: var(--vp-c-brand-soft);
  border-color: var(--vp-c-brand-1);
  color: var(--vp-c-brand-1);
}
.badge .check { font-size: 1rem; line-height: 1; }

.status-pill {
  font-size: 0.72rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  padding: 0.18rem 0.5rem;
  border-radius: 999px;
  color: var(--vp-c-brand-1);
  background: var(--vp-c-brand-soft);
}

.row { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center; }
button, .button-link {
  display: inline-block;
  text-decoration: none;
  background: var(--vp-c-brand-1);
  color: #fff;
  border: 0;
  border-radius: 8px;
  padding: 0.55rem 1rem;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.15s ease, opacity 0.15s ease;
}
button:hover:not(:disabled), .button-link:hover { background: var(--vp-c-brand-2); }
button:disabled { opacity: 0.45; cursor: not-allowed; }


.note { font-size: 0.85rem; color: var(--vp-c-text-2); margin: 0.6rem 0 0; }
.desc { font-size: 0.85rem; color: var(--vp-c-text-1); line-height: 1.55; margin: 0.4rem 0 0; }

.progress-block { margin-top: 0.85rem; }
.progress-track { width: 100%; height: 8px; background: var(--vp-c-divider); border-radius: 999px; overflow: hidden; }
.progress-fill { height: 100%; background: var(--vp-c-brand-1); transition: width 0.15s ease; }
.progress-label { font-size: 0.82rem; color: var(--vp-c-text-2); margin-top: 0.4rem; }


.log { background: #0c0e12; color: #e6e8ee; border: 1px solid var(--vp-c-divider); border-radius: 8px; padding: 0.85rem; overflow-x: auto; min-height: 160px; max-height: 360px; font-size: 0.82rem; line-height: 1.4; }
</style>
