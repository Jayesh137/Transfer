<script lang="ts">
  import { app } from "../state.svelte";
  import { slide } from "../motion";
  import Icon from "./Icon.svelte";

  let { onClose }: { onClose: () => void } = $props();
  let busy = $state(false);
  let error = $state<string | null>(null);

  async function clear() {
    busy = true;
    try {
      await app.clearHistory();
      onClose();
    } catch (e) {
      error = String(e);
      busy = false;
    }
  }
  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape") onClose();
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="scrim" onclick={onClose} role="presentation"></div>
<div class="sheet" role="alertdialog" aria-modal="true" aria-labelledby="clear-title" aria-describedby="clear-desc" transition:slide={{ from: 24 }}>
  <div class="head">
    <h2 id="clear-title">Clear history?</h2>
    <button class="icon-btn" onclick={onClose} aria-label="Close"><Icon name="x" /></button>
  </div>
  <p id="clear-desc">
    This empties the Transfer window on this laptop: everything you received from your iPhone and everything you sent to it.
    Your files stay in <strong>Documents › From iPhone</strong>. Any Send to iPhone link stops working.
  </p>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <div class="buttons">
    <button class="pill-btn" onclick={onClose}>Cancel</button>
    <button class="pill-btn danger" onclick={clear} disabled={busy}><Icon name="trash" size={13} />{busy ? "Clearing…" : "Clear history"}</button>
  </div>
</div>

<style>
  .scrim {
    position: absolute;
    inset: 0;
    background: rgba(10, 10, 20, 0.18);
    z-index: 10;
  }
  .sheet {
    position: absolute;
    left: 10px;
    right: 10px;
    bottom: 10px;
    z-index: 11;
    padding: 14px 16px 16px;
    border-radius: 20px;
    background: var(--sheet);
    box-shadow: var(--shadow-2), inset 0 0 0 1px var(--line);
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h2 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-lg);
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  p {
    margin: 6px 0 0;
    font-size: var(--text-sm);
    color: var(--text-2);
  }
  strong {
    color: var(--text);
    font-weight: 600;
  }
  .error {
    color: var(--warn);
    font-size: var(--text-xs);
  }
  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 16px;
  }
  .danger {
    color: #fff;
    background: #d4493f;
  }
  .danger:hover:not(:disabled) {
    background: #bf3d34;
  }
</style>
