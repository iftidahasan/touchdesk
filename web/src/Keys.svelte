<script>
  import { createEventDispatcher } from 'svelte';
  import { wsStore } from './stores.js';

  const dispatch = createEventDispatcher();

  let held = new Set();
  let prev = ' ';

  const modifiers = ['Control', 'Alt', 'Shift', 'Super'];
  const specialKeys = ['Home', 'End', 'PageUp', 'PageDown', ...Array.from({ length: 12 }, (_, i) => `F${i + 1}`)];
  const topRow = ['Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P'];
  const homeRow = ['A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L'];
  const bottomRow = ['Z', 'X', 'C', 'V', 'B', 'N', 'M'];

  function goBack() {
    dispatch('back');
  }

  function pressKey(key) {
    if (held.size > 0) {
      wsStore.send({ t: 'chord', mods: [...held], key });
      held.clear();
      updateModsUI();
    } else {
      wsStore.send({ t: 'key', k: key });
    }
  }

  function pressSpecial(key) {
    if (held.size > 0) {
      wsStore.send({ t: 'chord', mods: [...held], key });
      held.clear();
      updateModsUI();
    } else {
      wsStore.send({ t: 'key', k: key });
    }
  }

  function toggleMod(mod) {
    if (held.has(mod)) {
      held.delete(mod);
    } else {
      held.add(mod);
    }
    updateModsUI();
  }

  function updateModsUI() {
    modifiers.forEach((m) => {
      const btn = document.querySelector(`[data-m="${m}"]`);
      if (btn) {
        btn.classList.toggle('on', held.has(m));
      }
    });
  }

  function sendText(char) {
    if (held.size > 0) {
      pressKey(char.toLowerCase());
    } else {
      wsStore.send({ t: 'text', s: char });
    }
  }

  function handleInput(e) {
    const now = Array.from(e.target.value);
    const was = Array.from(prev);
    let i = 0;
    while (i < was.length && was[i] === now[i]) i++;

    for (let n = i; n < was.length; n++) {
      wsStore.send({ t: 'key', k: 'Backspace' });
    }

    if (now.length > i) {
      const text = now.slice(i).join('');
      if (held.size > 0) {
        text.split('').forEach((c) => sendText(c));
      } else {
        wsStore.send({ t: 'text', s: text });
      }
    }
    prev = e.target.value;
  }

  function handleKeydown(e) {
    if (e.key === 'Enter') {
      e.preventDefault();
      wsStore.send({ t: 'key', k: 'Enter' });
      e.target.value = prev = ' ';
    }
  }
</script>

<div class="keys-page">
  <header class="page-header">
    <button class="btn-back" onclick={goBack}>← Back</button>
    <h1>Keyboard</h1>
  </header>

  <div class="keys-scroll">
    <div class="mod-row">
      {#each modifiers as m}
        <button class="mod-key" class:on={held.has(m)} data-m={m} onclick={() => toggleMod(m)}>
          {m === 'Control' ? 'Ctrl' : m === 'Super' ? '⌘' : m}
        </button>
      {/each}
    </div>

    <div class="key-row">
      {#each topRow as k}
        <button class="key" onclick={() => pressKey(k)}>{k}</button>
      {/each}
      <button class="key key-del" onclick={() => pressSpecial('Backspace')}>Del</button>
    </div>

    <div class="key-row">
      {#each homeRow as k}
        <button class="key" onclick={() => pressKey(k)}>{k}</button>
      {/each}
      <button class="key key-enter" onclick={() => pressSpecial('Enter')}>Enter</button>
    </div>

    <div class="key-row bottom-row">
      {#each bottomRow as k}
        <button class="key" onclick={() => pressKey(k)}>{k}</button>
      {/each}
      <button class="key key-space" onclick={() => sendText(' ')}>Space</button>
    </div>

    <div class="key-row special-row">
      {#each specialKeys as k}
        <button class="key key-special" onclick={() => pressSpecial(k)}>{k}</button>
      {/each}
    </div>

    <div class="key-row text-row">
      <input bind:value={prev}
             oninput={handleInput}
             onkeydown={handleKeydown}
             placeholder="Type…"
             autocapitalize="off"
             autocomplete="off"
             autocorrect="off"
             spellcheck="false"
             class="text-input" />
    </div>
  </div>
</div>

<style>
  .keys-page {
    height: 100dvh;
    display: flex;
    flex-direction: column;
    padding: env(safe-area-inset-top) 16px env(safe-area-inset-bottom) 16px;
    background: #0c1420;
  }

  .page-header {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 20px;
  }

  .btn-back {
    background: #1a2638;
    border: 1px solid #2c3a52;
    border-radius: 10px;
    padding: 10px 16px;
    color: #eef3fa;
    font-size: 15px;
    cursor: pointer;
    white-space: nowrap;
  }

  .page-header h1 {
    flex: 1;
    margin: 0;
    font-size: 18px;
    font-weight: 600;
    color: #eef3fa;
  }

  .keys-scroll {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .mod-row {
    display: flex;
    gap: 8px;
    margin-bottom: 4px;
  }

  .mod-key {
    flex: 1;
    background: #1a2638;
    border: 1px solid #2c3a52;
    border-radius: 10px;
    padding: 12px 8px;
    color: #eef3fa;
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
  }

  .mod-key.on {
    background: #ffb224;
    color: #1a1200;
    border-color: #ffb224;
  }

  .key-row {
    display: flex;
    gap: 8px;
    justify-content: center;
    flex-wrap: wrap;
  }

  .key {
    background: #1a2638;
    border: 1px solid #2c3a52;
    border-radius: 12px;
    padding: 16px 8px;
    color: #eef3fa;
    font-size: 15px;
    font-weight: 600;
    cursor: pointer;
    min-width: 52px;
    min-height: 52px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .key.key-del {
    flex: 1;
  }

  .key.key-enter {
    flex: 1;
  }

  .key.key-space {
    flex: 3;
  }

  .key.key-special {
    flex: 1;
    font-size: 12px;
    padding: 10px 6px;
  }

  .text-row {
    display: flex;
    justify-content: center;
    padding: 8px;
  }

  .text-input {
    flex: 1;
    background: #1a2638;
    border: 1px solid #2c3a52;
    border-radius: 10px;
    padding: 12px 16px;
    color: #eef3fa;
    font-size: 15px;
    min-height: 44px;
    box-sizing: border-box;
  }
</style>
