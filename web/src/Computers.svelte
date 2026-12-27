<script>
  import { wsStore } from './stores.js';

  export let devices = [];
  export let onConnect;
  export let onAddDevice;

  let newName = '';
  let newHost = '';
  let newToken = '';
  let showDialog = false;
  let removing = null;

  function save() {
    localStorage.td = JSON.stringify(devices);
  }

  function connect(d) {
    wsStore.connect(d.host, d.token);
    if (onConnect) onConnect({ host: d.host, token: d.token });
  }

  function addDevice() {
    if (!newName || !newHost || !newToken) return;
    devices = [...devices, { name: newName.trim(), host: newHost.trim(), token: newToken.trim() }];
    save();
    newName = '';
    newHost = '';
    newToken = '';
    showDialog = false;
    if (onAddDevice) onAddDevice(newName.trim(), newHost.trim(), newToken.trim());
  }

  function removeDevice(index) {
    if (removing === index) {
      devices = devices.filter((_, i) => i !== index);
      save();
      removing = null;
    } else {
      removing = index;
      setTimeout(() => { removing = null; }, 3000);
    }
  }

  function getOnline(host) {
    return wsStore.connected;
  }

  // QR pairing from URL fragment
  if (typeof window !== 'undefined') {
    const token = new URLSearchParams(location.hash.slice(1)).get('pair');
    if (token) {
      history.replaceState(null, '', location.pathname);
      let i = devices.findIndex((d) => d.host === location.host);
      if (i < 0) i = devices.length;
      devices = [
        ...devices.slice(0, i),
        { name: devices[i]?.name || location.hostname.split('.')[0], host: location.host, token },
        ...devices.slice(i + 1),
      ];
      save();
    }
  }
</script>

<div class="computers-page">
  <header class="page-header">
    <h1>TouchDesk</h1>
    <button class="btn-add" on:click={() => { showDialog = true; }}>＋</button>
  </header>

  {#if devices.length === 0}
    <div class="empty">
      <h2>No computer yet</h2>
      <p>Add one with the pairing token shown in its terminal.</p>
      <button class="btn-primary" on:click={() => { showDialog = true; }}>Add computer</button>
    </div>
  {:else}
    <div class="device-list">
      {#each devices as d, i}
        <div class="device-card" class:online={wsStore.connected && wsStore.url}>
          <div class="card-info">
            <div class="card-name">{d.name}</div>
            <div class="card-host">{d.host}</div>
          </div>
          <div class="card-actions">
            <span class="status-dot" class:live={wsStore.connected}></span>
            <span class="status-text" class:live={wsStore.connected}>
              {wsStore.connected ? 'Online' : 'Offline'}
            </span>
            <button class="btn-connect" on:click={() => connect(d)}>Connect</button>
          </div>
          {#if removing === i}
            <button class="btn-remove-confirm" on:click={() => removeDevice(i)}>Remove?</button>
          {:else}
            <button class="btn-remove" on:click={() => removeDevice(i)}>－</button>
          {/if}
        </div>
      {/each}
    </div>
  {/if}

  {#if showDialog}
    <div class="dialog-backdrop" on:click={() => { showDialog = false; }}>
      <div class="dialog">
        <h3>Add computer</h3>
        <input bind:value={newName} placeholder="Name, e.g. Kali" />
        <input bind:value={newHost} placeholder="Address:port" />
        <input bind:value={newToken} placeholder="Pairing token" autocapitalize="off" autocomplete="off" />
        <div class="dialog-actions">
          <button class="btn-cancel" on:click={() => { showDialog = false; }}>Cancel</button>
          <button class="btn-primary" on:click={addDevice} disabled={!newName || !newHost || !newToken}>Add computer</button>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .computers-page {
    height: 100dvh;
    display: flex;
    flex-direction: column;
    padding: env(safe-area-inset-top) 16px env(safe-area-inset-bottom) 16px;
  }

  .page-header {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 24px;
  }

  .page-header h1 {
    flex: 1;
    margin: 0;
    font-size: 18px;
    font-weight: 600;
    color: #eef3fa;
  }

  .btn-add {
    background: #ffb224;
    color: #1a1200;
    border: none;
    border-radius: 10px;
    padding: 10px 20px;
    font-weight: 600;
    font-size: 14px;
    cursor: pointer;
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    flex: 1;
    text-align: center;
    color: #8b9bb4;
  }

  .empty h2 {
    color: #eef3fa;
    margin: 0 0 8px;
    font-size: 24px;
  }

  .empty p {
    margin: 0 0 16px;
    font-size: 14px;
  }

  .device-list {
    display: flex;
    flex-direction: column;
    gap: 12px;
    flex: 1;
    overflow-y: auto;
  }

  .device-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: #142033;
    border: 1px solid #2c3a52;
    border-radius: 14px;
    padding: 16px;
    gap: 16px;
  }

  .device-card.online {
    border-color: #3ddc97;
  }

  .card-info {
    flex: 1;
    min-width: 0;
  }

  .card-name {
    font-weight: 600;
    color: #eef3fa;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .card-host {
    font-size: 13px;
    color: #8b9bb4;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .card-actions {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .status-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #8b9bb4;
  }

  .status-dot.live {
    background: #3ddc97;
  }

  .status-text {
    font-size: 13px;
    color: #8b9bb4;
  }

  .status-text.live {
    color: #3ddc97;
  }

  .btn-connect {
    background: #ffb224;
    color: #1a1200;
    border: none;
    border-radius: 10px;
    padding: 8px 16px;
    font-weight: 600;
    font-size: 14px;
    cursor: pointer;
    white-space: nowrap;
  }

  .btn-remove {
    background: #1a2638;
    border: 1px solid #2c3a52;
    border-radius: 10px;
    width: 44px;
    height: 44px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #eef3fa;
    font-size: 20px;
    cursor: pointer;
  }

  .btn-remove-confirm {
    background: #ff4444;
    border: none;
    border-radius: 10px;
    width: 44px;
    height: 44px;
    color: #ffffff;
    font-size: 14px;
    cursor: pointer;
  }

  .dialog-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.6);
    z-index: 100;
  }

  .dialog {
    position: fixed;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: min(92vw, 360px);
    background: #0c1420;
    border: 1px solid #2c3a52;
    border-radius: 18px;
    padding: 24px;
    z-index: 101;
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
  }

  .dialog h3 {
    margin: 0 0 16px;
    color: #eef3fa;
    font-size: 18px;
  }

  .dialog input {
    width: 100%;
    margin: 0 0 12px;
    padding: 12px 16px;
    background: #1a2638;
    border: 1px solid #2c3a52;
    border-radius: 10px;
    color: #eef3fa;
    font-size: 15px;
    box-sizing: border-box;
  }

  .dialog-actions {
    display: flex;
    gap: 10px;
    margin-top: 4px;
  }

  .btn-cancel {
    flex: 1;
    background: #1a2638;
    border: 1px solid #2c3a52;
    border-radius: 10px;
    padding: 12px;
    color: #eef3fa;
    font-size: 15px;
    cursor: pointer;
  }

  .btn-primary {
    flex: 1;
    background: #ffb224;
    color: #1a1200;
    border: none;
    border-radius: 10px;
    padding: 12px;
    font-weight: 600;
    font-size: 15px;
    cursor: pointer;
  }

  .btn-primary:disabled {
    opacity: 0.5;
  }
</style>
