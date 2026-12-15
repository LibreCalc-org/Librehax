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
      After the RESET, the screen is supposed to stay black with a red LED, so don't worry about that.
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
      :class="{ active: activeStep === 3, done: step3done && step3.percent >= 100, locked: !usbSupported }"
    >
      <div class="card-head">
        <span class="badge">
          <span v-if="step3done && step3.percent >= 100" class="check" aria-hidden="true">&#10003;</span>
          <span v-else>3</span>
        </span>
        <h3>Flash Bootloader</h3>
        <span v-if="step3done && step3.percent >= 100" class="status-pill">Done</span>
      </div>
      <div class="row">
        <button :disabled="busy || !usbSupported" @click="runStep3">Connect &amp; Flash</button>
      </div>
      <p class="note">Connect to "DFU in FS Mode".</p>
      <p class="desc">Flashes the LibreCalc bootloader. If it says "Done." below but didn't boot into LibreCalc, press back RESET.</p>
      <div v-if="step3.visible" class="progress-block">
        <div class="progress-track">
          <div class="progress-fill" :style="{ width: step3.percent + '%' }"></div>
        </div>
        <div class="progress-label">{{ step3.label }} ({{ step3.percent }}%)</div>
      </div>
    </div>

    <div
      class="card"
      :class="{ active: activeStep === 4, done: step4done && step4.percent >= 100, locked: !usbSupported }"
    >
      <div class="card-head">
        <span class="badge">
          <span v-if="step4done && step4.percent >= 100" class="check" aria-hidden="true">&#10003;</span>
          <span v-else>4</span>
        </span>
        <h3>Flash LibreCalc</h3>
        <span v-if="step4done && step4.percent >= 100" class="status-pill">Done</span>
      </div>
      <div class="row">
        <button :disabled="busy || !usbSupported" @click="confirmStep4">Connect &amp; Flash</button>
      </div>
      <p class="note">Select "DFU" on the loaded LibreCalc bootloader menu first, then connect to "NumWorks Calculator".</p>
      <p class="desc">Optional. Flashes the LibreCalc OS into slot A.</p>
      <div v-if="step4.visible" class="progress-block">
        <div class="progress-track">
          <div class="progress-fill" :style="{ width: step4.percent + '%' }"></div>
        </div>
        <div class="progress-label">{{ step4.label }} ({{ step4.percent }}%)</div>
      </div>
    </div>

    <div
      class="card"
      :class="{ active: activeStep === 5, done: step5done && step5.percent >= 100, locked: !usbSupported }"
    >
      <div class="card-head">
        <span class="badge">
          <span v-if="step5done && step5.percent >= 100" class="check" aria-hidden="true">&#10003;</span>
          <span v-else>5</span>
        </span>
        <h3>Flash Slot B</h3>
        <span v-if="step5done && step5.percent >= 100" class="status-pill">Done</span>
      </div>
      <div class="row">
        <input
          type="file"
          accept=".dfu,.bin"
          class="file-input"
          :disabled="busy || !usbSupported"
          @change="onCustomFileChange"
        />
        <button :disabled="busy || !usbSupported || !customFile" @click="runStep5">
          Connect &amp; Flash
        </button>
      </div>
      <p class="note">Select "DFU" on the loaded LibreCalc bootloader menu first, then connect to "NumWorks Calculator".</p>
      <p class="desc">
        Optional. Select a custom <code>.dfu</code> or <code>.bin</code> firmware image to flash into Slot B.
        You can find the official Epsilon N0120 firmware <a href="https://my.numworks.com/firmwares/N0120/stable.dfu">here</a>.
        Anything in a <code>.dfu</code> below <code>0x90400000</code> (e.g. slot A or bootloaders) will be ignored.
        Statically linked files will almost certainly not work.
      </p>
      <div v-if="step5.visible" class="progress-block">
        <div class="progress-track">
          <div class="progress-fill" :style="{ width: step5.percent + '%' }"></div>
        </div>
        <div class="progress-label">{{ step5.label }} ({{ step5.percent }}%)</div>
      </div>
    </div>

    <div v-if="step4done && step4.percent >= 100" class="complete-banner">
      <span class="check" aria-hidden="true">&#10003;</span>
      <span>All steps complete. LibreCalc has been flashed.</span>
    </div>

    <pre v-if="hasError" ref="logEl" class="log">{{ logText }}</pre>

    <div
      v-if="showStep4Warning"
      class="modal-backdrop"
      @click.self="cancelStep4"
      @keydown.esc="cancelStep4"
    >
      <div
        class="modal"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="step4-warning-title"
        aria-describedby="step4-warning-desc"
      >
        <div class="modal-head">
          <img class="banner-icon" :src="iconUrl" alt="" aria-hidden="true" />
          <h3 id="step4-warning-title">LibreCalc OS is in early alpha</h3>
        </div>
        <p id="step4-warning-desc" class="modal-body">
          LibreCalc OS is still in early alpha and has no real use over Epsilon yet.
          We are actively developing it to make it better!
          Are you sure you want to flash it?
        </p>
        <div class="modal-actions">
          <button ref="cancelBtn" class="btn-secondary" @click="cancelStep4">Cancel</button>
          <button @click="continueStep4">Continue</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, nextTick, onMounted } from 'vue'
import { withBase } from 'vitepress'
import { loadNwlink } from '../lib/nwlink-browser.js'
import nwaAssetUrl from '../assets/librehax-n0120.nwa?url'
import dfuAssetUrl from '../assets/librecalc-bootloader.dfu?url'
import lcDfuAssetUrl from '../assets/librecalc-firmware.dfu?url'

const iconUrl = withBase('/icon.png')

const usbSupported = ref(true)

onMounted(() => {
  usbSupported.value = 'usb' in navigator
})

const NWA_VID = 0x0483
const NWA_PID = 0xA291
const DFU_VID = 0x0483
const DFU_PID = 0xDF11

const FLASH_BASE = 0x08000000

const DFU_DNLOAD = 0x01
const DFU_UPLOAD = 0x02
const DFU_GETSTATUS = 0x03
const DFU_CLRSTATUS = 0x04
const DFU_GETSTATE = 0x05
const DFU_ABORT = 0x06

const DFU_STATE_IDLE = 2
const DFU_STATE_DNLOAD_BUSY = 4
const DFU_STATE_DNLOAD_IDLE = 5
const DFU_STATE_ERROR = 10

const busy = ref(false)
const hasError = ref(false)
const logText = ref('')
const logEl = ref(null)
const step1 = ref({ visible: false, percent: 0, label: '' })
const step2 = ref({ visible: false, percent: 0, label: '' })
const step3 = ref({ visible: false, percent: 0, label: '' })
const step4 = ref({ visible: false, percent: 0, label: '' })

const step1done = ref(false)
const step2done = ref(false)
const step3done = ref(false)
const step4done = ref(false)

const SLOT_A_BASE = 0x90000000
const SLOT_B_BASE = 0x90400000
const EXT_FLASH_END = 0x90800000

const step5 = ref({ visible: false, percent: 0, label: '' })
const step5done = ref(false)
const customFile = ref(null)

function onCustomFileChange(event) {
  customFile.value = event.target.files?.[0] ?? null
  step5done.value = false
  step5.value = { visible: false, percent: 0, label: '' }
}

const activeStep = computed(() => {
  if (!(step1done.value && step1.value.percent >= 100)) return 1
  if (!step2done.value) return 2
  if (!(step3done.value && step3.value.percent >= 100)) return 3
  if (!(step4done.value && step4.value.percent >= 100)) return 4
  return 0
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

function sleep(ms) {
  return new Promise((r) => setTimeout(r, ms))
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

async function flashExternalSegments(segments, stepRef, doneLog) {
  const totalBytes = segments.reduce((acc, s) => acc + s.payload.length, 0) || 1

  const device = await navigator.usb.requestDevice({
    filters: [{ vendorId: NWA_VID, productId: NWA_PID }],
  })
  await device.open()
  try {
    log(`Device: ${device.manufacturerName || '?'} / ${device.productName || '?'}`)
    if (device.configuration === null) await device.selectConfiguration(1)
    await device.claimInterface(0)

    const LC_FALLBACK_LAYOUT = '@Flash/0x08000000/04*128Kg/0x90000000/08*004Kg,01*032Kg,127*064Kg'
    const iface = device.configuration.interfaces[0]
    let extAlt = null
    let extSectors = null
    for (const alt of iface.alternates) {
      const layoutStr = alt.interfaceName || LC_FALLBACK_LAYOUT
      const sectors = parseMemoryLayout(layoutStr)
      if (sectors.some((s) => s.start >= SLOT_A_BASE)) {
        extAlt = alt.alternateSetting
        extSectors = sectors.filter((s) => s.start >= SLOT_A_BASE)
        break
      }
    }
    if (extAlt === null || !extSectors) {
      throw new Error('No alternate interface covers external flash')
    }
    await device.selectAlternateInterface(0, extAlt)

    const xferSize = 1024
    const initSt = await dfuClearToIdle(device)
    log(`DFU initial state=${initSt.state} status=${initSt.status}`)

    const sectorsToErase = []
    const seenSectors = new Set()
    for (const seg of segments) {
      const segEnd = seg.addr + seg.payload.length
      for (const sec of extSectors) {
        if (sec.end > seg.addr && sec.start < segEnd && !seenSectors.has(sec.start)) {
          seenSectors.add(sec.start)
          sectorsToErase.push(sec.start)
        }
      }
    }

    let erasedCount = 0
    const erased = new Set()
    let writtenBytes = 0

    for (const seg of segments) {
      log(`Flashing ${seg.payload.length} bytes at ${hex(seg.addr, 8)}...`)
      const segEnd = seg.addr + seg.payload.length
      for (const sec of extSectors) {
        if (sec.end > seg.addr && sec.start < segEnd && !erased.has(sec.start)) {
          erased.add(sec.start)
          log(`Erasing sector ${hex(sec.start, 8)}`)
          stepRef.value = {
            visible: true,
            percent: Math.round((erasedCount / Math.max(sectorsToErase.length, 1)) * 15),
            label: `Erasing ${hex(sec.start, 8)}...`,
          }
          await dfuClearToIdle(device)
          await dfuseCmd(device, 0x41, sec.start)
          erasedCount++
        }
      }
      await dfuseCmd(device, 0x21, seg.addr)
      for (let offset = 0, block = 2; offset < seg.payload.length; offset += xferSize, block++) {
        const chunk = seg.payload.subarray(offset, Math.min(offset + xferSize, seg.payload.length))
        await dfuDnloadAndWait(device, block, chunk)
        writtenBytes += chunk.length
        stepRef.value = {
          visible: true,
          percent: 15 + Math.round((writtenBytes / totalBytes) * 85),
          label: 'Flashing external flash...',
        }
      }
    }

    stepRef.value = { visible: true, percent: 100, label: 'Done.' }
    log(doneLog)
  } finally {
    try { await device.close() } catch {}
  }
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

function parseDfuSeSegments(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
  const dec = new TextDecoder()
  if (bytes.length < 11 + 274 + 16 || dec.decode(bytes.subarray(0, 5)) !== 'DfuSe') {
    throw new Error('Invalid DfuSe .dfu file')
  }
  const suffix = bytes.length - 16
  if (bytes[10] !== 1 || dec.decode(bytes.subarray(11, 17)) !== 'Target') {
    throw new Error('Unsupported DfuSe target layout')
  }
  const targetSize = view.getUint32(11 + 266, true)
  if (11 + 274 + targetSize !== suffix) {
    throw new Error('Invalid DfuSe target size')
  }
  const count = view.getUint32(11 + 270, true)
  let cursor = 11 + 274
  const segments = []
  for (let i = 0; i < count; i++) {
    const addr = view.getUint32(cursor, true)
    const size = view.getUint32(cursor + 4, true)
    const payload = bytes.subarray(cursor + 8, cursor + 8 + size)
    if (payload.length !== size) throw new Error('Truncated DfuSe element')
    segments.push({ addr, payload })
    cursor += 8 + size
  }
  return segments
}

function parseMemoryLayout(desc) {
  const parts = desc.split('/').slice(1)
  const sectors = []
  for (let i = 0; i + 1 < parts.length; i += 2) {
    let addr = parseInt(parts[i], 16)
    for (const region of parts[i + 1].split(',')) {
      const m = region.trim().match(/^(\d+)\*(\d+)([BKMG])([a-g])?$/i)
      if (!m) continue
      const count = parseInt(m[1], 10)
      let size = parseInt(m[2], 10)
      const unit = m[3].toUpperCase()
      if (unit === 'K') size *= 1024
      else if (unit === 'M') size *= 1024 * 1024
      for (let j = 0; j < count; j++) {
        sectors.push({ start: addr, end: addr + size })
        addr += size
      }
    }
  }
  return sectors
}

async function dfuGetStatus(device, iface = 0) {
  const res = await device.controlTransferIn(
    { requestType: 'class', recipient: 'interface', request: DFU_GETSTATUS, value: 0, index: iface },
    6
  )
  if (res.status !== 'ok') throw new Error(`DFU_GETSTATUS transfer failed: ${res.status}`)
  if (!res.data || res.data.byteLength < 6) {
    throw new Error(`DFU_GETSTATUS short read: ${res.data ? res.data.byteLength : 0} bytes`)
  }
  const d = res.data
  const raw = Array.from({ length: d.byteLength }, (_, i) => hex(d.getUint8(i), 2)).join(' ')
  return {
    status: d.getUint8(0),
    pollTimeout: d.getUint8(1) | (d.getUint8(2) << 8) | (d.getUint8(3) << 16),
    state: d.getUint8(4),
    raw,
  }
}

async function dfuClearToIdle(device, iface = 0) {
  let st = await dfuGetStatus(device, iface)
  if (st.state === DFU_STATE_ERROR) {
    const clr = await device.controlTransferOut({
      requestType: 'class', recipient: 'interface', request: DFU_CLRSTATUS, value: 0, index: iface,
    })
    if (clr.status !== 'ok') throw new Error(`DFU_CLRSTATUS failed: ${clr.status}`)
    st = await dfuGetStatus(device, iface)
  }
  if (st.state !== DFU_STATE_IDLE) {
    const abt = await device.controlTransferOut({
      requestType: 'class', recipient: 'interface', request: DFU_ABORT, value: 0, index: iface,
    })
    if (abt.status !== 'ok') throw new Error(`DFU_ABORT failed: ${abt.status}`)
    st = await dfuGetStatus(device, iface)
  }
  return st
}

async function dfuDnloadAndWait(device, blockNum, data, iface = 0) {
  const outRes = await device.controlTransferOut(
    { requestType: 'class', recipient: 'interface', request: DFU_DNLOAD, value: blockNum, index: iface },
    data
  )
  if (outRes.status !== 'ok') throw new Error(`DFU_DNLOAD (block=${blockNum}) failed: ${outRes.status}`)
  await sleep(10)
  const deadline = Date.now() + 30000
  let st
  while (true) {
    if (Date.now() > deadline) throw new Error(`DFU poll timed out (state=${st?.state})`)
    st = await dfuGetStatus(device, iface)
    if (st.status !== 0) throw new Error(`DFU error status=${st.status} state=${st.state} raw=[${st.raw}]`)
    if (st.state === DFU_STATE_DNLOAD_BUSY) {
      await sleep(Math.max(st.pollTimeout, 5))
      continue
    }
    if (st.state === DFU_STATE_DNLOAD_IDLE || st.state === DFU_STATE_IDLE) return st
    throw new Error(`Unexpected DFU state=${st.state}`)
  }
}

async function dfuseCmd(device, cmd, addr) {
  const buf = new ArrayBuffer(5)
  const v = new DataView(buf)
  v.setUint8(0, cmd)
  v.setUint32(1, addr >>> 0, true)
  await dfuDnloadAndWait(device, 0, buf)
}

async function flashDfu() {
  step3.value = { visible: true, percent: 0, label: 'Connecting...' }
  const bytes = await fetchAsset(dfuAssetUrl)
  const segments = parseDfuSeSegments(bytes)
  const totalBytes = segments.reduce((acc, s) => acc + s.payload.length, 0) || 1

  const device = await navigator.usb.requestDevice({
    filters: [{ vendorId: DFU_VID, productId: DFU_PID }],
  })
  await device.open()
  try {
    log(`DFU device: ${device.manufacturerName || '?'} / ${device.productName || '?'}`)
    if (device.configuration === null) await device.selectConfiguration(1)
    await device.claimInterface(0)

    const alt0 = device.configuration.interfaces[0].alternates.find((a) => a.alternateSetting === 0)
    const layoutStr = alt0?.interfaceName || '@Internal Flash   /0x08000000/8*128Kg'
    const sectors = parseMemoryLayout(layoutStr)
    const xferSize = 1024

    await device.selectAlternateInterface(0, 0)
    const initSt = await dfuClearToIdle(device)
    log(`DFU initial state=${initSt.state} status=${initSt.status}`)

    const sectorsToErase = []
    const seenSectors = new Set()
    for (const seg of segments) {
      const segEnd = seg.addr + seg.payload.length
      for (const sec of sectors) {
        if (sec.end > seg.addr && sec.start < segEnd && !seenSectors.has(sec.start)) {
          seenSectors.add(sec.start)
          sectorsToErase.push(sec.start)
        }
      }
    }

    let erasedCount = 0
    const erased = new Set()
    let writtenBytes = 0

    for (const seg of segments) {
      log(`Flashing ${seg.payload.length} bytes at ${hex(seg.addr, 8)}...`)
      const segEnd = seg.addr + seg.payload.length
      for (const sec of sectors) {
        if (sec.end > seg.addr && sec.start < segEnd && !erased.has(sec.start)) {
          erased.add(sec.start)
          log(`Erasing sector ${hex(sec.start, 8)}`)
          step3.value = {
            visible: true,
            percent: Math.round((erasedCount / Math.max(sectorsToErase.length, 1)) * 15),
            label: 'Erasing flash...',
          }
          await dfuseCmd(device, 0x41, sec.start)
          erasedCount++
        }
      }
      await dfuseCmd(device, 0x21, seg.addr)
      for (let offset = 0, block = 2; offset < seg.payload.length; offset += xferSize, block++) {
        const chunk = seg.payload.subarray(offset, Math.min(offset + xferSize, seg.payload.length))
        await dfuDnloadAndWait(device, block, chunk)
        writtenBytes += chunk.length
        step3.value = {
          visible: true,
          percent: 15 + Math.round((writtenBytes / totalBytes) * 75),
          label: 'Flashing bootloader...',
        }
      }
    }

    step3.value = { visible: true, percent: 95, label: 'Starting bootloader...' }
    log('Leaving DFU: jumping into the new bootloader...')
    try {
      await dfuClearToIdle(device)
      await dfuseCmd(device, 0x21, FLASH_BASE)
      await dfuDnloadAndWait(device, 0, new Uint8Array(0))
    } catch (err) {
      if (err?.name !== 'NetworkError' && err?.name !== 'NotFoundError') {
        throw err
      }
      log(`DFU leave ended: ${err.message}`)
    }
    step3.value = { visible: true, percent: 100, label: 'Done.' }
    log('Done. If the screen stays black, press the rear RESET button.')
  } finally {
    try { await device.close() } catch {}
  }
}

async function flashLibreCalcDfu() {
  step4.value = { visible: true, percent: 0, label: 'Connecting...' }
  const bytes = await fetchAsset(lcDfuAssetUrl)
  const segments = parseDfuSeSegments(bytes).filter((s) => s.addr >= SLOT_A_BASE)
  if (segments.length === 0) throw new Error('No external flash segments in LibreCalc DFU')
  await flashExternalSegments(segments, step4, 'LibreCalc OS flashed to Slot A.')
}

async function flashSlotBDfu() {
  if (!customFile.value) return
  step5.value = { visible: true, percent: 0, label: 'Reading file...' }
  const bytes = new Uint8Array(await customFile.value.arrayBuffer())
  const isDfuSe = bytes.length >= 5 && new TextDecoder().decode(bytes.subarray(0, 5)) === 'DfuSe'

  let segments
  if (isDfuSe) {
    const extSegments = parseDfuSeSegments(bytes).filter((s) => s.addr >= SLOT_A_BASE)
    if (extSegments.length === 0) {
      throw new Error('No external flash segments found in custom .dfu')
    }

    const slotBSegments = extSegments.filter((s) => s.addr >= SLOT_B_BASE)

    if (slotBSegments.length > 0) {
      segments = slotBSegments
    } else {
      segments = extSegments.map((seg) => ({
        addr: seg.addr + (SLOT_B_BASE - SLOT_A_BASE),
        payload: seg.payload,
      }))
    }

    for (const seg of segments) {
      if (seg.addr + seg.payload.length > EXT_FLASH_END) {
        throw new Error(`Segment exceeds Slot B bounds (${hex(seg.addr, 8)})`)
      }
    }
  } else {
    if (bytes.length === 0 || SLOT_B_BASE + bytes.length > EXT_FLASH_END) {
      throw new Error('Binary file is empty or exceeds 4 MB Slot B limit')
    }
    segments = [{ addr: SLOT_B_BASE, payload: bytes }]
  }

  step5.value = { visible: true, percent: 0, label: 'Connecting...' }
  await flashExternalSegments(segments, step5, 'Custom file flashed to Slot B.')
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
const runStep3 = () => runStep(flashDfu, step3, step3done)
const runStep4 = () => runStep(flashLibreCalcDfu, step4, step4done)

const showStep4Warning = ref(false)
const cancelBtn = ref(null)

function confirmStep4() {
  if (busy.value) return
  showStep4Warning.value = true
  nextTick(() => cancelBtn.value?.focus())
}

function cancelStep4() {
  showStep4Warning.value = false
}

function continueStep4() {
  showStep4Warning.value = false
  runStep4()
}
const runStep5 = () => runStep(flashSlotBDfu, step5, step5done)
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
button {
  background: var(--vp-c-brand-1);
  color: #fff;
  border: 0;
  border-radius: 8px;
  padding: 0.55rem 1rem;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.15s ease, opacity 0.15s ease;
}
button:hover:not(:disabled) { background: var(--vp-c-brand-2); }
button:disabled { opacity: 0.45; cursor: not-allowed; }

.file-input {
  font-size: 0.85rem;
  color: var(--vp-c-text-1);
  background: var(--vp-c-bg);
  border: 1px solid var(--vp-c-divider);
  border-radius: 8px;
  padding: 0.35rem 0.6rem;
  max-width: 100%;
}
.file-input::file-selector-button {
  background: var(--vp-c-bg-soft);
  color: var(--vp-c-text-1);
  border: 1px solid var(--vp-c-divider);
  border-radius: 6px;
  padding: 0.3rem 0.65rem;
  margin-right: 0.6rem;
  font-weight: 600;
  cursor: pointer;
}
.file-input:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.note { font-size: 0.85rem; color: var(--vp-c-text-2); margin: 0.6rem 0 0; }
.desc { font-size: 0.85rem; color: var(--vp-c-text-1); line-height: 1.55; margin: 0.4rem 0 0; }

.progress-block { margin-top: 0.85rem; }
.progress-track { width: 100%; height: 8px; background: var(--vp-c-divider); border-radius: 999px; overflow: hidden; }
.progress-fill { height: 100%; background: var(--vp-c-brand-1); transition: width 0.15s ease; }
.progress-label { font-size: 0.82rem; color: var(--vp-c-text-2); margin-top: 0.4rem; }

.complete-banner {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  margin: 1.1rem 0;
  padding: 0.85rem 1.1rem;
  border-radius: 10px;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--vp-c-brand-1);
  background: var(--vp-c-brand-soft);
  border: 1px solid var(--vp-c-brand-1);
}
.complete-banner .check { font-size: 1.15rem; }

.modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 1000;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1rem;
  background: rgba(0, 0, 0, 0.55);
}
.modal {
  width: 100%;
  max-width: 440px;
  background: var(--vp-c-bg);
  border: 1px solid var(--vp-c-divider);
  border-top: 4px solid var(--vp-c-brand-1);
  border-radius: 12px;
  padding: 1.1rem 1.25rem;
  box-shadow: 0 20px 50px -20px rgba(0, 0, 0, 0.6);
}
.modal-head { display: flex; align-items: center; gap: 0.6rem; }
.modal-head h3 { margin: 0; font-size: 1.05rem; }
.modal-body { font-size: 0.9rem; color: var(--vp-c-text-1); line-height: 1.55; margin: 0.7rem 0 1.1rem; }
.modal-actions { display: flex; justify-content: flex-end; gap: 0.6rem; }
.btn-secondary {
  background: var(--vp-c-bg-soft);
  color: var(--vp-c-text-1);
  border: 1px solid var(--vp-c-divider);
}
.btn-secondary:hover:not(:disabled) { background: var(--vp-c-default-soft, var(--vp-c-bg-soft)); }

.log { background: #0c0e12; color: #e6e8ee; border: 1px solid var(--vp-c-divider); border-radius: 8px; padding: 0.85rem; overflow-x: auto; min-height: 160px; max-height: 360px; font-size: 0.82rem; line-height: 1.4; }
</style>
