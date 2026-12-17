<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { api, type Item } from "../api";
  import { isPreviewable, timeLabel } from "../format";
  import { dragOut } from "../drag";
  import Icon from "./Icon.svelte";

  let { items, fresh = false }: { items: Item[]; fresh?: boolean } = $props();

  const shown = $derived(items.slice(0, 6));
  const extra = $derived(items.length - shown.length);
  const cols = $derived(items.length === 2 || items.length === 4 ? 2 : 3);

  function dragAll(e: DragEvent) {
    e.preventDefault();
    const first = items.find(isPreviewable);
    void dragOut(items.map((i) => i.path!).filter(Boolean), first?.path ?? undefined);
  }
</script>

<div class="stack" style:--cols={cols}>
  <div class="grid">
    {#each shown as item, i (item.id)}
      <button
        class="cell"
        draggable="true"
        ondragstart={(e) => {
          e.preventDefault();
          void dragOut([item.path!], isPreviewable(item) ? item.path! : undefined);
        }}
        onclick={() => item.path && api.openPath(item.path)}
        aria-label={`Open ${item.name}`}
        title={item.name}
      >
        {#if isPreviewable(item)}
          <img src={convertFileSrc(item.path!)} alt="" loading="lazy" decoding="async" />
        {:else}
          <span class="placeholder"><Icon name="image" size={18} /><small>{item.name.split(".").pop()?.toUpperCase()}</small></span>
        {/if}
        {#if i === shown.length - 1 && extra > 0}
          <span class="more">+{extra}</span>
        {/if}
      </button>
    {/each}
  </div>
  <div class="foot" draggable="true" ondragstart={dragAll} role="group" aria-label="Drag to move all photos">
    <span>{items.length} photos</span>
    <span class="meta">{timeLabel(items[items.length - 1].createdAt)}
      <span class="tick" class:draw={fresh} aria-label="Delivered">
        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5" pathLength="1" /></svg>
      </span>
    </span>
  </div>
</div>

<style>
  .stack {
    width: 264px;
    padding: 5px;
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow-1), inset 0 0 0 1px var(--line);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(var(--cols), 1fr);
    gap: 3px;
    border-radius: 12px;
    overflow: hidden;
  }
  .cell {
    position: relative;
    aspect-ratio: 1;
    overflow: hidden;
    background: var(--surface-sunk);
  }
  .cell img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    transition: transform var(--dur) var(--ease-out);
  }
  .cell:hover img {
    transform: scale(1.04);
  }
  .placeholder {
    display: grid;
    place-items: center;
    align-content: center;
    gap: 2px;
    height: 100%;
    color: var(--text-2);
  }
  .placeholder small {
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.04em;
  }
  .more {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: var(--text-lg);
    font-weight: 600;
    color: white;
    background: rgba(10, 10, 16, 0.45);
  }
  .foot {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 7px 6px 3px;
    font-size: var(--text-sm);
    font-weight: 550;
    cursor: grab;
  }
  .meta {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: var(--text-xs);
    font-weight: 400;
    color: var(--text-2);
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
</style>
