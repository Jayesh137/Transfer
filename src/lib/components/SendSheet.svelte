<script lang="ts">
  import { api, type PhoneShare } from "../api";
  import { formatBytes } from "../format";
  import { slide } from "../motion";
  import Icon from "./Icon.svelte";

  // `paths`: files dropped on the window (null when opened from the footer button).
  let { paths, onClose }: { paths: string[] | null; onClose: () => void } = $props();

  const TTL_MS = 15 * 60 * 1000;
  let share = $state<PhoneShare | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);
  let endsAt = $state(0);
  let now = $state(Date.now());

  async function offer(list: string[]) {
    if (!list.length) return;
    busy = true;
    error = null;
    try {
      share = await api.shareToPhone(list);
      endsAt = Date.now() + TTL_MS;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function choose() {
    await offer(await api.pickFiles());
  }

  $effect(() => {
    if (paths?.length) void offer(paths);
  });

  // The link stops working when this sheet closes.
  $effect(() => () => void api.stopSharing());

  $effect(() => {
    if (!share) return;
    const t = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(t);
  });

  const left = $derived(Math.max(0, endsAt - now));
  const expired = $derived(share !== null && left === 0);
  const clock = $derived(`${Math.floor(left / 60000)}:${String(Math.floor((left % 60000) / 1000)).padStart(2, "0")}`);
  const total = $derived(share?.files.reduce((n, f) => n + f.size, 0) ?? 0);

  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape") onClose();
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="scrim" onclick={onClose} role="presentation"></div>
<div class="sheet" role="dialog" aria-modal="true" aria-labelledby="send-title" transition:slide={{ from: 24 }}>
  <div class="head">
    <h2 id="send-title">Send to iPhone</h2>
    <button class="icon-btn" onclick={onClose} aria-label="Close"><Icon name="x" /></button>
  </div>

  {#if share && !expired}
    <p class="lead">Point your iPhone's <strong>Camera</strong> at this code and tap the link. Keep this open until your iPhone has the files.</p>
    <div class="qr-frame"><div class="qr">{@html share.qrSvg}</div></div>
    <ul class="files">
      {#each share.files.slice(0, 3) as f (f.name)}
        <li><Icon name="file" size={13} /><span class="name">{f.name}</span><span class="size">{formatBytes(f.size)}</span></li>
      {/each}
      {#if share.files.length > 3}<li class="more">and {share.files.length - 3} more · {formatBytes(total)} in all</li>{/if}
    </ul>
    <div class="foot">
      <span class="timer" aria-live="off">Link ends in {clock}</span>
      <button class="linkish" onclick={choose} disabled={busy}>Send something else</button>
    </div>
  {:else}
    <p class="lead">
      {#if expired}The link has ended.{/if}
      Drag files onto this window, or choose them. You'll get a code to scan with your iPhone's Camera.
    </p>
    <button class="drop" onclick={choose} disabled={busy}>
      <Icon name="send" size={26} stroke={1.5} />
      <strong>{busy ? "Getting ready…" : "Choose files"}</strong>
      <span>or drop them here</span>
    </button>
  {/if}

  {#if error}<p class="error" role="alert">{error}</p>{/if}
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
  .files {
    list-style: none;
    margin: 14px 0 0;
    padding: 0;
    display: grid;
    gap: 5px;
  }
  .files li {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: var(--text-sm);
    color: var(--text-2);
  }
  .files .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text);
  }
  .files .size,
  .files .more {
    font-size: var(--text-xs);
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }
  .foot {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-top: 12px;
    padding-top: 10px;
    border-top: 1px solid var(--line);
  }
  .timer {
    font-size: var(--text-xs);
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }
  .linkish {
    font-size: var(--text-sm);
    color: var(--accent);
  }
  .linkish:hover {
    text-decoration: underline;
  }
  .drop {
    width: 100%;
    display: grid;
    justify-items: center;
    gap: 4px;
    padding: 26px 12px;
    border-radius: 16px;
    border: 1.5px dashed var(--accent-a30);
    background: var(--accent-a09);
    color: var(--accent);
    transition: background var(--dur-fast) var(--ease-out);
  }
  .drop:hover:not(:disabled) {
    background: var(--accent-a30);
  }
  .drop strong {
    margin-top: 4px;
    font-size: var(--text-md, 15px);
    font-weight: 600;
  }
  .drop span {
    font-size: var(--text-xs);
    color: var(--text-2);
  }
  .error {
    margin: 10px 0 0;
    font-size: var(--text-xs);
    color: var(--warn);
  }
</style>
