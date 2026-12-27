<script>
  import Computers from './Computers.svelte';
  import Viewer from './Viewer.svelte';
  import Keys from './Keys.svelte';
  import { wsStore } from './stores.js';

  let view = 'computers';
  let currentHost = '';
  let currentToken = '';

  let devices = JSON.parse(localStorage.td || '[]');

  function handleConnect(event) {
    currentHost = event.host;
    currentToken = event.token;
    view = 'viewer';
  }

  function handleBack() {
    view = 'computers';
    wsStore.disconnect();
  }

  function handleKeysOpen() {
    view = 'keys';
  }

  function handleKeysClose() {
    view = 'viewer';
  }

  function handleAddDevice(event) {
    devices.push({ name: event.detail.name, host: event.detail.host, token: event.detail.token });
    localStorage.td = JSON.stringify(devices);
  }
</script>

{#if view === 'computers'}
  <Computers
    {devices}
    onConnect={handleConnect}
    onAddDevice={handleAddDevice}
  />
{:else if view === 'viewer'}
  <Viewer {currentHost} {currentToken} onBack={handleBack} onKeysOpen={handleKeysOpen} />
{:else if view === 'keys'}
  <Keys onBack={handleBack} />
{/if}

<style>
  :global(body) {
    margin: 0;
    height: 100dvh;
    overflow: hidden;
    background: #0c1420;
    color: #eef3fa;
    font: 15px system-ui, sans-serif;
    touch-action: none;
  }
  #app {
    height: 100%;
  }
</style>
