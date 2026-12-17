<script lang="ts">
  import { api, type Item } from "../api";
  import { domainOf, formatBytes, isPreviewable, kindOf, timeLabel } from "../format";
  import { dragOut } from "../drag";
  import Icon from "./Icon.svelte";
  import { previewOf } from "../preview.svelte";

  let { item, fresh = false }: { item: Item; fresh?: boolean } = $props();

  const kind = $derived(kindOf(item));
  const missing = $derived(item.status === "missing");
  const pv = previewOf(() => item);
  const preview = $derived(pv.src);
  const time = $derived(timeLabel(item.createdAt));
  const icon = $derived(
    ({ image: "image", video: "video", doc: "file", link: "link", text: "text", failed: "alert" } as const)[kind],
  );
  const ext = $derived(item.name.includes(".") ? item.name.split(".").pop()!.toUpperCase().slice(0, 4) : "");

  let copied = $state(false);
  let imgFailed = $state(false);

  async function copy() {
    await api.copyText(item.text ?? "");
    copied = true;
    setTimeout(() => (copied = false), 1400);
  }
  function open() {
    if (item.path && !missing) void api.openPath(item.path);
  }
  function reveal(e: Event) {
    e.stopPropagation();
    if (item.path && !missing) void api.revealPath(item.path);
  }
  function onDragStart(e: DragEvent) {
    e.preventDefault();
    if (item.path && !missing) void dragOut([item.path], isPreviewable(item) ? item.path : undefined);
  }
  function onKey(e: KeyboardEvent) {
    if (e.key === "Enter") open();
  }
</script>

{#snippet meta(extra?: string)}
  <span class="meta">
    {#if extra}<span>{extra}</span><span aria-hidden="true">·</span>{/if}
    <span>{time}</span>
    {#if !missing}
      <span class="tick" class:draw={fresh} aria-label="Delivered">
        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5" pathLength="1" /></svg>
      </span>
    {/if}
  </span>
{/snippet}

{#if kind === "failed"}
  <div class="bubble failed" role="note">
    <span class="badge warn"><Icon name="alert" size={16} /></span>
    <div class="body">
      <span class="name">{item.name} didn't finish</span>
      <span class="hint">Send it again from your iPhone.</span>
    </div>
  </div>
{:else if kind === "link"}
  <div class="bubble card">
    <div class="link-head">
      <span class="badge accent"><Icon name="link" size={15} /></span>
      <div class="body">
        <span class="name">{domainOf(item.text ?? "")}</span>
        <span class="url" title={item.text}>{item.text}</span>
      </div>
    </div>
    <div class="row-actions">
      <button class="pill-btn" onclick={copy}><Icon name={copied ? "check" : "copy"} size={13} />{copied ? "Copied" : "Copy"}</button>
      <button class="pill-btn primary" onclick={() => api.openUrl(item.text ?? "")}><Icon name="external" size={13} />Open</button>
      {@render meta()}
    </div>
  </div>
{:else if kind === "text"}
  <div class="bubble card">
    <p class="text">{item.text}</p>
    <div class="row-actions">
      <button class="pill-btn" onclick={copy}><Icon name={copied ? "check" : "copy"} size={13} />{copied ? "Copied" : "Copy"}</button>
      {@render meta()}
    </div>
  </div>
{:else if preview && !imgFailed}
  <div
    class="photo"
    draggable="true"
    ondragstart={onDragStart}
    onclick={open}
    onkeydown={onKey}
    tabindex="0"
    role="button"
    aria-label={`Open ${item.name}`}
    title={item.name}
  >
    <img src={preview} alt={item.name} loading="lazy" decoding="async" onerror={() => (imgFailed = true)} />
    <span class="caption">{@render meta()}</span>
  </div>
{:else if pv.loading}
  <div class="photo developing" aria-label={`Loading preview of ${item.name}`}>
    <span class="caption">{@render meta()}</span>
  </div>
{:else}
  <div
    class="bubble tile"
    class:missing
    draggable={!missing}
    ondragstart={onDragStart}
    onclick={open}
    onkeydown={onKey}
    tabindex="0"
    role="button"
    aria-label={missing ? `${item.name}, moved or deleted` : `Open ${item.name}`}
  >
    <span class="badge {kind}">
      <Icon name={icon} size={16} />
      {#if ext && kind !== "image" && kind !== "video"}<span class="ext">{ext}</span>{/if}
    </span>
    <div class="body">
      <span class="name" title={item.name}>{item.name}</span>
      {@render meta(missing ? "Moved or deleted" : formatBytes(item.size))}
    </div>
    {#if !missing}
      <button class="icon-btn reveal" onclick={reveal} aria-label="Show in folder" title="Show in folder">
        <Icon name="folder" size={15} />
      </button>
    {/if}
  </div>
{/if}

<style>
  .bubble {
    position: relative;
    max-width: 100%;
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow-1), inset 0 0 0 1px var(--line);
    -webkit-backdrop-filter: blur(20px);
    backdrop-filter: blur(20px);
  }

  /* file tile */
  .tile {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 9px 10px 9px 9px;
    cursor: pointer;
    transition: background var(--dur-fast) var(--ease-out), transform var(--dur-fast) var(--ease-out);
  }
  .tile:hover {
    background: var(--surface-hover);
  }
  .tile:active {
    transform: scale(0.99);
  }
  .tile.missing {
    opacity: 0.6;
    cursor: default;
  }
  .body {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
  }
  .name {
    font-weight: 550;
    font-size: 13.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .badge {
    position: relative;
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    flex-shrink: 0;
    border-radius: 11px;
    color: var(--accent);
    background: var(--accent-soft);
  }
  .badge.video {
    color: #c2417a;
    background: rgba(194, 65, 122, 0.11);
  }
  .badge.image {
    color: #2f8f6e;
    background: rgba(47, 143, 110, 0.12);
  }
  .badge.doc {
    color: #3a6fd8;
    background: rgba(58, 111, 216, 0.11);
  }
  .badge.warn {
    color: var(--warn);
    background: var(--warn-soft);
  }
  @media (prefers-color-scheme: dark) {
    .badge.video { color: #f08ab5; }
    .badge.image { color: #6fd3ad; }
    .badge.doc { color: #8fb0f5; }
  }
  .ext {
    position: absolute;
    bottom: -4px;
    right: -6px;
    padding: 1px 4px;
    border-radius: 5px;
    font-size: 8.5px;
    font-weight: 700;
    letter-spacing: 0.03em;
    color: var(--text-2);
    background: var(--surface-hover);
    box-shadow: 0 0 0 1px var(--line-strong);
  }
  .reveal {
    opacity: 0;
    width: 28px;
    height: 28px;
    transition: opacity var(--dur-fast) var(--ease-out);
  }
  .tile:hover .reveal,
  .tile:focus-within .reveal {
    opacity: 1;
  }

  /* meta line + delivered tick */
  .meta {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: var(--text-xs);
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .tick {
    display: inline-grid;
    color: var(--live);
  }
  .tick.draw path {
    stroke-dasharray: 1;
    stroke-dashoffset: 1;
    animation: draw 380ms 120ms var(--ease-out) forwards;
  }
  @keyframes draw {
    to {
      stroke-dashoffset: 0;
    }
  }

  /* photo */
  .photo {
    position: relative;
    margin: 0;
    border-radius: var(--radius-lg);
    overflow: hidden;
    cursor: pointer;
    box-shadow: var(--shadow-2);
    line-height: 0;
    transition: transform var(--dur) var(--ease-out);
  }
  /* HEIC preview being decoded: a photo-sized frame with a soft sweep. */
  .photo.developing {
    width: 248px;
    height: 186px;
    cursor: default;
    background: var(--surface-sunk) linear-gradient(100deg, transparent 30%, var(--accent-a09) 50%, transparent 70%) 0 0 / 200% 100%;
    animation: develop 1.6s var(--ease-out) infinite;
  }
  @keyframes develop {
    from {
      background-position: 100% 0;
    }
    to {
      background-position: -100% 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .photo.developing {
      animation: none;
    }
  }
  .photo:hover {
    transform: translateY(-1px);
  }
  .photo img {
    display: block;
    max-width: 248px;
    max-height: 280px;
    min-width: 120px;
    min-height: 90px;
    object-fit: cover;
  }
  .photo .caption {
    position: absolute;
    right: 7px;
    bottom: 7px;
    line-height: 1;
    padding: 4px 7px;
    border-radius: var(--radius-pill);
    background: rgba(10, 10, 16, 0.45);
    -webkit-backdrop-filter: blur(10px);
    backdrop-filter: blur(10px);
  }
  .photo .caption :global(.meta),
  .photo .caption :global(.tick) {
    color: white;
  }

  /* link + text cards */
  .card {
    padding: 11px 12px 10px;
    width: 100%;
  }
  .link-head {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .link-head .badge {
    width: 32px;
    height: 32px;
    border-radius: 9px;
  }
  .url {
    font-size: var(--text-sm);
    color: var(--text-2);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    word-break: break-all;
    user-select: text;
  }
  .text {
    margin: 0 0 10px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    display: -webkit-box;
    -webkit-line-clamp: 8;
    line-clamp: 8;
    -webkit-box-orient: vertical;
    overflow: hidden;
    user-select: text;
    cursor: text;
  }
  .row-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 10px;
  }
  .text + .row-actions {
    margin-top: 0;
  }
  .row-actions :global(.meta) {
    margin-left: auto;
  }

  /* failed */
  .failed {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 9px 12px 9px 9px;
    background: transparent;
    box-shadow: inset 0 0 0 1px var(--line-strong);
    border: 1px dashed transparent;
  }
  .hint {
    font-size: var(--text-xs);
    color: var(--text-2);
  }
</style>
