(() => {
  const BASE = new URL('.', document.currentScript.src);
  const canvas = document.getElementById('c');
  const ctx = canvas.getContext('2d', { alpha: false });
  const err = document.getElementById('err');
  const W = canvas.width, H = canvas.height;

  const down = new Set();
  const edge = new Set();
  const mouse = { x: W / 2, y: H / 2, down: [false, false, false], edge: [false, false, false] };
  let wheel = 0;

  const CODES = {
    Escape: 0x1B, Space: 0x20, Tab: 0x09, Enter: 0x0D, ShiftLeft: 0x10, ShiftRight: 0x10,
    ArrowLeft: 0x25, ArrowUp: 0x26, ArrowRight: 0x27, ArrowDown: 0x28,
    Digit0: 0x30, Digit1: 0x31, Digit2: 0x32, Digit3: 0x33, Digit4: 0x34, Digit5: 0x35,
    KeyA: 0x41, KeyB: 0x42, KeyC: 0x43, KeyD: 0x44, KeyE: 0x45, KeyF: 0x46, KeyG: 0x47,
    KeyH: 0x48, KeyI: 0x49, KeyJ: 0x4A, KeyK: 0x4B, KeyL: 0x4C, KeyM: 0x4D, KeyN: 0x4E,
    KeyO: 0x4F, KeyP: 0x50, KeyQ: 0x51, KeyR: 0x52, KeyS: 0x53, KeyT: 0x54, KeyU: 0x55,
    KeyV: 0x56, KeyW: 0x57, KeyX: 0x58, KeyY: 0x59, KeyZ: 0x5A,
    BracketLeft: 0xDB, BracketRight: 0xDD,
    F7: 0x76, F8: 0x77, F9: 0x78, F10: 0x79, F11: 0x7A,
  };
  const vkOf = (e) => {
    if (CODES[e.code] !== undefined) return CODES[e.code];
    if (e.key && e.key.length === 1) return e.key.toUpperCase().charCodeAt(0);
    return 0;
  };
  const toLogical = (e) => {
    const r = canvas.getBoundingClientRect();
    mouse.x = Math.min(W, Math.max(0, (e.clientX - r.left) * W / r.width));
    mouse.y = Math.min(H, Math.max(0, (e.clientY - r.top) * H / r.height));
  };

  window.addEventListener('keydown', (e) => {
    const vk = vkOf(e);
    if (!vk) return;
    if (['Space', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Tab', 'F11'].includes(e.code)) e.preventDefault();
    if (!down.has(vk)) edge.add(vk);
    down.add(vk);
  });
  window.addEventListener('keyup', (e) => {
    const vk = vkOf(e);
    if (vk) down.delete(vk);
  });
  window.addEventListener('blur', () => { down.clear(); mouse.down = [false, false, false]; });
  canvas.addEventListener('pointerdown', (e) => {
    canvas.focus();
    canvas.setPointerCapture(e.pointerId);
    toLogical(e);
    const b = e.button === 2 ? 1 : e.button === 1 ? 2 : 0;
    mouse.down[b] = true; mouse.edge[b] = true;
  });
  canvas.addEventListener('pointermove', toLogical);
  const up = (e) => {
    toLogical(e);
    const b = e.button === 2 ? 1 : e.button === 1 ? 2 : 0;
    mouse.down[b] = false;
  };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('contextmenu', (e) => e.preventDefault());
  canvas.addEventListener('wheel', (e) => { wheel += -Math.sign(e.deltaY); e.preventDefault(); }, { passive: false });

  const tt = { memory: null, image: null, dst: null };
  let api = null;
  let current = 'freetri';

  function save(namePtr, nameLen, dataPtr, dataLen) {
    try {
      const mem = new Uint8Array(api.memory.buffer);
      const name = new TextDecoder().decode(mem.subarray(namePtr, namePtr + nameLen));
      const data = mem.slice(dataPtr, dataPtr + dataLen);
      const url = URL.createObjectURL(new Blob([data], { type: 'text/plain' }));
      const a = document.createElement('a');
      a.href = url;
      a.download = name;
      document.body.appendChild(a);
      a.click();
      a.remove();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
    } catch (e) {
      if (err) err.textContent = 'save failed: ' + e.message;
    }
  }

  const imports = {
    tinytri: {
      tt_present(ptr, w, h) {
        if (!tt.image || tt.image.width !== w || tt.image.height !== h) {
          tt.image = ctx.createImageData(w, h);
          tt.dst = new Uint32Array(tt.image.data.buffer);
        }
        const src = new Uint32Array(tt.memory.buffer, ptr, w * h);
        const dst = tt.dst;
        for (let i = 0; i < dst.length; i++) {
          const c = src[i];
          dst[i] = (c & 0xff00ff00) | ((c & 0xff) << 16) | ((c >>> 16) & 0xff);
        }
        ctx.putImageData(tt.image, 0, 0);
      },
      tt_key_down: (vk) => (down.has(vk & 0xff) ? 1 : 0),
      tt_key_pressed: (vk) => (edge.has(vk & 0xff) ? 1 : 0),
      tt_mouse_x: () => mouse.x,
      tt_mouse_y: () => mouse.y,
      tt_mouse_down: (b) => (mouse.down[b & 3] ? 1 : 0),
      tt_mouse_pressed: (b) => (mouse.edge[b & 3] ? 1 : 0),
      tt_wheel: () => { const w = wheel; wheel = 0; return w; },
      tt_canvas_w: () => W,
      tt_canvas_h: () => H,
      tt_save: save,
    },
  };

  const demo = {
    setDemo(name) {
      if (name !== 'freetri' && name !== 'tinyblend') return;
      current = name;
    },
    importObj(text) {
      if (!api) return false;
      const bytes = new TextEncoder().encode(text);
      if (bytes.length === 0 || bytes.length > 32 * 1024 * 1024) return false;
      const ptr = api.tt_alloc(bytes.length);
      if (!ptr) return false;
      new Uint8Array(api.memory.buffer, ptr, bytes.length).set(bytes);
      try {
        return api.tt_import(ptr, bytes.length) === 1;
      } catch (_) {
        return false;
      }
    },
    get demo() { return current; },
  };
  window.tinytri = demo;

  async function start() {
    const url = new URL('tinytri_web.wasm', BASE).href;
    let inst;
    try {
      inst = await WebAssembly.instantiateStreaming(fetch(url), imports);
    } catch (_) {
      const buf = await (await fetch(url)).arrayBuffer();
      inst = await WebAssembly.instantiate(buf, imports);
    }
    api = inst.instance.exports;
    tt.memory = api.memory;
    let last = performance.now();
    function frame(now) {
      const dt = Math.min(50, now - last);
      last = now;
      try {
        if (current === 'tinyblend') {
          api.tt_tinyblend_frame(dt);
        } else {
          api.tt_freetri_frame(dt);
        }
      } catch (e) {
        if (err) err.textContent = String(e);
        throw e;
      }
      edge.clear();
      mouse.edge = [false, false, false];
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  }
  start().catch((e) => {
    if (err) err.textContent = 'load failed: ' + e.message;
  });
})();
