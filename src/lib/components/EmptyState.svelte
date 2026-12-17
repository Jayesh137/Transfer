<script lang="ts">
  import Icon from "./Icon.svelte";

  let { searching, receiving, onPair }: { searching: boolean; receiving: boolean; onPair: () => void } = $props();
</script>

<div class="empty">
  {#if searching}
    <span class="glyph small"><Icon name="search" size={20} /></span>
    <p class="title">No matches</p>
    <p class="sub">Try another name or word.</p>
  {:else}
    <div class="art" aria-hidden="true">
      <span class="device phone"><Icon name="phone" size={22} /></span>
      <span class="flow" class:live={receiving}><i></i><i></i><i></i></span>
      <span class="device laptop">
        <svg width="26" height="22" viewBox="0 0 26 22" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"><rect x="4" y="2" width="18" height="13" rx="2" /><path d="M1.5 19.5h23" stroke-linecap="round" /></svg>
      </span>
    </div>
    <p class="title">Ready when you are</p>
    <p class="sub">On your iPhone, tap <strong>Share</strong>, then <strong>Transfer</strong>.<br />Files land here and in <strong>Documents › From iPhone</strong>.</p>
    <button class="pill-btn primary" onclick={onPair}><Icon name="qr" size={14} />Set up your iPhone</button>
  {/if}
</div>

<style>
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 0 32px 24px;
    text-align: center;
  }
  .art {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-bottom: 18px;
  }
  .device {
    display: grid;
    place-items: center;
    width: 54px;
    height: 54px;
    border-radius: 17px;
    background: var(--surface);
    box-shadow: var(--shadow-2), inset 0 0 0 1px var(--line);
    color: var(--text-2);
  }
  .laptop {
    color: var(--accent);
  }
  .flow {
    display: flex;
    gap: 6px;
  }
  .flow i {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--line-strong);
  }
  .flow.live i {
    background: var(--accent);
    opacity: 0.25;
    animation: hop 1.6s var(--ease-out) infinite;
  }
  .flow.live i:nth-child(2) {
    animation-delay: 0.18s;
  }
  .flow.live i:nth-child(3) {
    animation-delay: 0.36s;
  }
  @keyframes hop {
    0%,
    60%,
    100% {
      opacity: 0.25;
      transform: none;
    }
    30% {
      opacity: 1;
      transform: translateX(2px);
    }
  }
  .glyph {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 14px;
    background: var(--surface-sunk);
    color: var(--text-2);
    margin-bottom: 8px;
  }
  .title {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-lg);
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  .sub {
    margin: 0 0 14px;
    font-size: var(--text-sm);
    color: var(--text-2);
    line-height: 1.55;
  }
  .sub strong {
    color: var(--text);
    font-weight: 600;
  }
</style>
