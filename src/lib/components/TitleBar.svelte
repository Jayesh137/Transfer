<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Icon from "./Icon.svelte";
  import StatusPill from "./StatusPill.svelte";

  let {
    name,
    receiving,
    searchOpen,
    onToggleReceiving,
    onToggleSearch,
    onPair,
    onClear,
  }: {
    name: string;
    receiving: boolean;
    searchOpen: boolean;
    onToggleReceiving: () => void;
    onToggleSearch: () => void;
    onPair: () => void;
    onClear: () => void;
  } = $props();

  const win = () => getCurrentWindow();
</script>

<header class="bar" data-tauri-drag-region>
  <div class="identity" data-tauri-drag-region>
    <span class="mark" aria-hidden="true">
      <Icon name="arrowDown" size={13} stroke={2.4} />
    </span>
    <div class="names" data-tauri-drag-region>
      <span class="app" data-tauri-drag-region>Transfer</span>
      <span class="device" data-tauri-drag-region>{name}</span>
    </div>
  </div>

  <div class="actions">
    <StatusPill {receiving} onToggle={onToggleReceiving} />
    <button class="icon-btn" class:on={searchOpen} onclick={onToggleSearch} aria-label="Search" title="Search">
      <Icon name="search" />
    </button>
    <button class="icon-btn" onclick={onPair} aria-label="Pair your iPhone" title="Pair your iPhone">
      <Icon name="qr" />
    </button>
    <button class="icon-btn" onclick={onClear} aria-label="Clear history" title="Clear history">
      <Icon name="trash" />
    </button>
    <span class="sep" aria-hidden="true"></span>
    <button class="icon-btn" onclick={() => win().minimize()} aria-label="Minimise" title="Minimise">
      <Icon name="minus" />
    </button>
    <button class="icon-btn close" onclick={() => win().close()} aria-label="Close and stop receiving" title="Close — stops receiving">
      <Icon name="x" />
    </button>
  </div>
</header>

<style>
  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 48px;
    padding: 0 8px 0 14px;
    flex-shrink: 0;
  }
  .identity {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .mark {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 7px;
    color: white;
    background: linear-gradient(145deg, #7b7bf0, #4c4cc8);
    box-shadow: 0 2px 6px -1px rgba(76, 76, 200, 0.45), inset 0 1px 0 rgba(255, 255, 255, 0.25);
    flex-shrink: 0;
  }
  .names {
    display: flex;
    flex-direction: column;
    line-height: 1.15;
    min-width: 0;
  }
  .app {
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 13.5px;
    letter-spacing: -0.01em;
  }
  .device {
    font-size: var(--text-xs);
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .actions :global(.pill) {
    margin-right: 4px;
  }
  .sep {
    width: 1px;
    height: 16px;
    background: var(--line-strong);
    margin: 0 4px;
  }
  .icon-btn.on {
    background: var(--accent-soft);
    color: var(--accent);
  }
  .close:hover {
    background: #d93a3a;
    color: white;
  }
</style>
