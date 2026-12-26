<script>
  import { onMount, onDestroy, createEventDispatcher } from 'svelte';
  import { wsStore, fpsStore } from './stores.js';

  const dispatch = createEventDispatcher();

  export let host = '';
  export let token = '';

  let imgSrc = '';
  let pad = false;
  let keysOpen = false;
  let statusText = 'Offline';
  let statusLive = false;
  let fps = 0;
  let connected = false;

  // Gesture state
  let zoom = 1;
  let px = 0;
  let py = 0;
  let cur = { x: 0.5, y: 0.5 };
  const pts = new Map();
  let armed = false;
  let swipe = 0;
  let start = null;
  let moved = false;
  let dragging = false;
  let hold = null;
  let pinch = null;
  let lastSent = 0;

  const unsubscribe = wsStore.subscribe(() => {
    connected = wsStore.connected;
    statusText = wsStore.connected ? 'Online' : 'Check token';
    statusLive = wsStore.connected;
    imgSrc = wsStore.url;
    fpsStore.frames = wsStore.frames;
  });

  onMount(() => {
    if (host && token) {
      wsStore.connect(host, token);
    }

    const tick = (now) => {
      if (fpsStore.tick(now)) {
        fps = fpsStore.fps;
      }
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });

  onDestroy(() => {
    unsubscribe();
    if (hold) clearTimeout(hold);
  });

  function clamp(v) {
    return Math.min(1, Math.max(0, v));
  }

  function norm(p) {
    const imgEl = document.getElementById('screen');
    if (!imgEl) return { x: 0, y: 0 };
    const r = imgEl.getBoundingClientRect();
    return {
      x: clamp((p.x - r.left) / r.width),
      y: clamp((p.y - r.top) / r.height),
    };
  }

  function drawCursor() {
    const imgEl = document.getElementById('screen');
    const stageEl = document.getElementById('stage');
    const cursor = document.getElementById('cursor');
    if (!imgEl || !stageEl || !cursor) return;
    const r = imgEl.getBoundingClientRect();
    const s = stageEl.getBoundingClientRect();
    cursor.style.display = pad && imgSrc ? 'block' : 'none';
    cursor.style.left = r.left - s.left + cur.x * r.width + 'px';
    cursor.style.top = r.top - s.top + cur.y * r.height + 'px';
  }

  function moveTo() {
    wsStore.send({ t: 'move', ...cur });
    drawCursor();
  }

  function apply() {
    const imgEl = document.getElementById('screen');
    if (!imgEl) return;
    imgEl.style.transform = `translate(${px}px,${py}px) scale(${zoom})`;
    drawCursor();
  }

  function getPair() {
    const vals = [...pts.values()];
    if (vals.length < 2) return null;
    const [a, b] = vals;
    return {
      d: Math.hypot(a.x - b.x, a.y - b.y),
      x: (a.x + b.x) / 2,
      y: (a.y + b.y) / 2,
    };
  }

  function goBack() {
    wsStore.disconnect();
    dispatch('back');
  }

  function togglePad() {
    pad = !pad;
    drawCursor();
  }

  function toggleKeys() {
    keysOpen = !keysOpen;
    dispatch(keysOpen ? 'keysopen' : 'keysclose');
  }

  function rightClick() {
    wsStore.send({ t: 'rightclick' });
  }

  function resetZoom() {
    zoom = 1;
    px = 0;
    py = 0;
    apply();
  }

  // Pointer handlers
  function onPointerDown(e) {
    const imgEl = document.getElementById('screen');
    if (!imgEl || !imgSrc || e.target.closest('button,input,select')) return;
    document.getElementById('stage')?.setPointerCapture(e.pointerId);
    const p = { x: e.clientX, y: e.clientY };
    pts.set(e.pointerId, p);

    if (pts.size === 2) {
      if (hold) clearTimeout(hold);
      moved = true;
      if (dragging) {
        wsStore.send({ t: 'up' });
        dragging = false;
      }
      pinch = getPair();
    } else {
      start = p;
      moved = false;
      armed = false;
      swipe = 0;
      hold = setTimeout(() => {
        armed = true;
        navigator.vibrate?.(30);
      }, 450);
    }
  }

  function onPointerMove(e) {
    const old = pts.get(e.pointerId);
    if (!old) return;
    const p = { x: e.clientX, y: e.clientY };
    pts.set(e.pointerId, p);

    if (pts.size === 2) {
      const n = getPair();
      if (!n) return;
      const ratio = n.d / pinch.d;
      const dy = n.y - pinch.y;
      if (Math.abs(ratio - 1) > 0.03) {
        zoom = Math.min(5, Math.max(1, zoom * ratio));
        if (zoom === 1) px = py = 0;
        pinch = n;
        apply();
      } else if (Math.abs(dy) > 18) {
        wsStore.send({ t: 'scroll', dy: dy > 0 ? -1 : 1 });
        pinch = n;
      }
      return;
    }

    if (!start || (!moved && Math.hypot(p.x - start.x, p.y - start.y) < 8)) return;
    clearTimeout(hold);
    moved = true;

    if (pad) {
      const r = imgEl?.getBoundingClientRect() || { width: 1, height: 1 };
      cur = {
        x: clamp(cur.x + (p.x - old.x) * 1.4 / r.width),
        y: clamp(cur.y + (p.y - old.y) * 1.4 / r.height),
      };
    } else if (!armed && !dragging) {
      if (!swipe) {
        cur = norm(start);
        moveTo();
      }
      swipe += p.y - old.y || 0.01;
      if (Math.abs(swipe) > 18) {
        wsStore.send({ t: 'scroll', dy: swipe > 0 ? -1 : 1 });
        swipe = 0.01;
      }
      return;
    } else {
      if (!dragging) {
        cur = norm(start);
        moveTo();
        wsStore.send({ t: 'down' });
        dragging = true;
      }
      cur = norm(p);
    }

    if (Date.now() - lastSent > 25) {
      lastSent = Date.now();
      moveTo();
    }
  }

  function onPointerUp(e) {
    if (!pts.delete(e.pointerId)) return;
    if (hold) clearTimeout(hold);
    if (pts.size) {
      start = null;
      return;
    }
    if (dragging) {
      moveTo();
      wsStore.send({ t: 'up' });
    } else if (armed && !moved && e.type === 'pointerup') {
      if (!pad) {
        cur = norm(start);
        moveTo();
      }
      wsStore.send({ t: 'rightclick' });
    } else if (!moved && e.type === 'pointerup') {
      if (!pad) {
        cur = norm(start);
        moveTo();
      }
      wsStore.send({ t: 'down' });
      wsStore.send({ t: 'up' });
    }
    dragging = false;
  }

  function onPointerCancel(e) {
    onPointerUp(e);
  }

  // Two-finger tap to open keyboard
  let two = 0;
  function onStagePointerDown(e) {
    if (pts.size === 2) two = Date.now();
  }
  function onStagePointerUp(e) {
    if (two && !pts.size) {
      if (Date.now() - two < 250) toggleKeys();
      two = 0;
    }
  }
</script>

<div class="viewer-page">
  <header class="viewer-header">
    <button class="btn-back" onclick={goBack}>← Back</button>
    <span class="status-indicator" class:live={statusLive}>
      <span class="dot" class:live={statusLive}></span>
      <span class="text">{statusText}</span>
    </span>
    {#if fps > 0}
      <span class="fps">{fps} fps</span>
    {/if}
    <button class="btn-more" onclick={toggleKeys}>More</button>
  </header>

  <div id="stage" class="stage"
        onpointerdown={onPointerDown}
        onpointermove={onPointerMove}
        onpointerup={onPointerUp}
        onpointercancel={onPointerCancel}
        onclick={onStagePointerDown}
        onauxclick={onStagePointerUp}>
    <img id="screen"
         src={imgSrc}
         class="remote-screen"
         style:transform={zoom === 1 && px === 0 && py === 0 ? undefined : `translate(${px}px,${py}px) scale(${zoom})`}
         alt="remote screen" />
    <div id="cursor" class="cursor"></div>
    {#if !imgSrc}
      <div class="empty">
        <p>Connecting to remote screen...</p>
      </div>
    {/if}
  </div>

  <footer class="viewer-footer">
    <button class="btn-mode" class:on={pad} onclick={togglePad}>
      {pad ? 'Trackpad' : 'Touch'}
    </button>
    <button class="btn-keys" class:on={keysOpen} onclick={toggleKeys}>Keys</button>
    <button class="btn-right" onclick={rightClick}>Right click</button>
    <button class="btn-fit" onclick={resetZoom}>Reset zoom</button>
  </footer>
</div>

<style>
  .viewer-page {
    height: 100dvh;
    display: flex;
    flex-direction: column;
    padding: env(safe-area-inset-top) 0 env(safe-area-inset-bottom) 0;
    background: #000;
  }

  .viewer-header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px;
    background: rgba(0, 0, 0, 0.6);
    z-index: 10;
  }

  .btn-back {
    background: #1a2638;
    border: 1px solid #2c3a52;
    border-radius: 10px;
    padding: 8px 14px;
    color: #eef3fa;
    font-size: 14px;
    cursor: pointer;
    white-space: nowrap;
  }

  .status-indicator {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: #8b9bb4;
  }

  .status-indicator.live .text {
    color: #3ddc97;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #8b9bb4;
  }

  .dot.live {
    background: #3ddc97;
  }

  .fps {
    font-size: 13px;
    color: #8b9bb4;
    font-variant-numeric: tabular-nums;
  }

  .btn-more {
    background: #1a2638;
    border: 1px solid #2c3a52;
    border-radius: 10px;
    padding: 8px 14px;
    color: #eef3fa;
    font-size: 14px;
    cursor: pointer;
    white-space: nowrap;
  }

  .stage {
    flex: 1;
    position: relative;
    overflow: hidden;
    background: #000;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .remote-screen {
    max-width: 100%;
    max-height: 100%;
    user-select: none;
    -webkit-user-select: none;
    -webkit-touch-callout: none;
    pointer-events: none;
    display: block;
  }

  .remote-screen:not([src]) {
    display: none;
  }

  .cursor {
    position: absolute;
    width: 16px;
    height: 16px;
    margin: -8px;
    border: 2px solid #ffb224;
    border-radius: 50%;
    pointer-events: none;
    display: none;
    z-index: 20;
    transform: translate(-50%, -50%);
  }

  .empty {
    color: #8b9bb4;
    font-size: 14px;
    text-align: center;
  }

  .viewer-footer {
    display: flex;
    gap: 8px;
    padding: 10px 16px;
    background: #0c1420;
    border-top: 1px solid #2c3a52;
    z-index: 10;
  }

  .viewer-footer button {
    flex: 1;
    background: #1a2638;
    border: 1px solid #2c3a52;
    border-radius: 12px;
    padding: 10px;
    color: #eef3fa;
    font-size: 14px;
    cursor: pointer;
    white-space: nowrap;
  }

  .viewer-footer button.on {
    background: #ffb224;
    color: #1a1200;
    border-color: #ffb224;
    font-weight: 600;
  }
</style>
