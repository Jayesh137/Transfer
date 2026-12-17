<script lang="ts">
  import { api } from "../api";
  import { app } from "../state.svelte";
  import { slide } from "../motion";
  import Icon from "./Icon.svelte";

  let { onClose }: { onClose: () => void } = $props();

  let qr = $state<string | null>(null);
  let showCode = $state(false);
  let token = $state("");
  let copied = $state(false);

  $effect(() => {
    void app.status?.address; // refresh when the network changes
    api.pairQr().then((svg) => (qr = svg));
  });

  // The phone's setup page only shows the pairing code while this sheet is open.
  $effect(() => {
    api.setPairing(true);
    return () => void api.setPairing(false);
  });

  let linking = $state(false);
  let linkResult = $state<{ ok: boolean; text: string } | null>(null);
  async function linkOther() {
    linking = true;
    linkResult = null;
    try {
      const name = await api.linkLaptops();
      linkResult = { ok: true, text: `Linked with ${name}. Your iPhone's Transfer shortcut now sends to whichever laptop is open.` };
      showCode = false;
    } catch (e) {
      linkResult = { ok: false, text: String(e) };
    } finally {
      linking = false;
    }
  }

  async function reveal() {
    token = await api.getToken();
    showCode = true;
  }
  async function copy() {
    await api.copyText(token);
    copied = true;
    setTimeout(() => (copied = false), 1400);
  }
  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape") onClose();
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="scrim" onclick={onClose} role="presentation"></div>
<div class="sheet" role="dialog" aria-modal="true" aria-labelledby="pair-title" transition:slide={{ from: 24 }}>
  <div class="head">
    <h2 id="pair-title">Pair your iPhone</h2>
    <button class="icon-btn" onclick={onClose} aria-label="Close"><Icon name="x" /></button>
  </div>
  <p class="lead">Point your iPhone's <strong>Camera</strong> at this code and tap the link. Keep this open until you've copied the code.</p>

  <div class="qr-frame">
    {#if qr}
      <div class="qr">{@html qr}</div>
    {:else}
      <div class="qr empty"><Icon name="wifiOff" size={28} /><span>Connect to a network to pair</span></div>
    {/if}
  </div>

  <dl class="facts">
    <div><dt>Name</dt><dd>{app.status?.name}</dd></div>
    <div><dt>Address</dt><dd>{app.status?.address ?? "—"}</dd></div>
  </dl>

  <div class="code">
    {#if showCode}
      <code>{token}</code>
      <button class="pill-btn" onclick={copy}><Icon name={copied ? "check" : "copy"} size={13} />{copied ? "Copied" : "Copy"}</button>
    {:else}
      <button class="linkish" onclick={reveal}>Show pairing code</button>
    {/if}
  </div>
  <p class="note">The code lets your iPhone send to this laptop. Keep it to yourself.</p>

  <div class="link">
    <div class="link-text">
      <strong>Already set up on another laptop?</strong>
      <span>Open this sheet there too, then link. One Shortcut will send to whichever laptop is open.</span>
    </div>
    <button class="pill-btn" onclick={linkOther} disabled={linking}>
      <Icon name="link" size={13} />{linking ? "Looking…" : "Link"}
    </button>
  </div>
  {#if linkResult}
    <p class="link-result" class:ok={linkResult.ok} role="status">{linkResult.text}</p>
  {/if}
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
  .lead {
    margin: 4px 0 14px;
    font-size: var(--text-sm);
    color: var(--text-2);
  }
  .lead strong {
    color: var(--text);
    font-style: normal;
    font-weight: 600;
  }
  .qr-frame {
    display: grid;
    place-items: center;
  }
  /* Always dark-on-white so phone cameras can read it, even in dark mode. */
  .qr {
    width: 188px;
    height: 188px;
    padding: 10px;
    border-radius: 16px;
    background: #fff;
    box-shadow: 0 0 0 1px var(--line), var(--shadow-1);
  }
  .qr :global(svg) {
    width: 100%;
    height: 100%;
    display: block;
  }
  .qr.empty {
    display: grid;
    place-items: center;
    align-content: center;
    gap: 8px;
    color: #6a6a7a;
    font-size: var(--text-xs);
    text-align: center;
  }
  .facts {
    margin: 14px 0 0;
    display: grid;
    gap: 4px;
  }
  .facts div {
    display: flex;
    justify-content: space-between;
    font-size: var(--text-sm);
  }
  dt {
    color: var(--text-2);
  }
  dd {
    margin: 0;
    font-variant-numeric: tabular-nums;
    user-select: text;
  }
  .code {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 12px;
    min-height: 28px;
  }
  code {
    flex: 1;
    font-size: 10.5px;
    color: var(--text-2);
    word-break: break-all;
    user-select: text;
  }
  .linkish {
    font-size: var(--text-sm);
    color: var(--accent);
  }
  .linkish:hover {
    text-decoration: underline;
  }
  .note {
    margin: 8px 0 0;
    font-size: var(--text-xs);
    color: var(--text-3);
  }
  .link {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 12px;
    padding-top: 12px;
    border-top: 1px solid var(--line);
  }
  .link-text {
    flex: 1;
    display: grid;
    gap: 2px;
    font-size: var(--text-xs);
    color: var(--text-2);
  }
  .link-text strong {
    font-size: var(--text-sm);
    font-weight: 600;
    color: var(--text);
  }
  .link-result {
    margin: 8px 0 0;
    font-size: var(--text-xs);
    color: var(--warn);
  }
  .link-result.ok {
    color: var(--live);
  }
</style>
