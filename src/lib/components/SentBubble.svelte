<script lang="ts">
  import { api, type Item } from "../api";
  import { formatBytes, timeLabel } from "../format";
  import { previewOf } from "../preview.svelte";
  import Icon from "./Icon.svelte";

  // A file sent from this laptop to the iPhone ("Send to iPhone").
  let { item }: { item: Item } = $props();
  const pv = previewOf(() => item);
  const isImage = $derived(item.mime.startsWith("image/"));
  const opened = $derived(item.text === "opened");
  let broken = $state(false);
</script>

<button class="sent" onclick={() => item.path && api.openPath(item.path)} title={item.name} aria-label={`Sent to iPhone: ${item.name}`}>
  <span class="thumb">
    {#if isImage && pv.src && !broken}
      <img src={pv.src} alt="" loading="lazy" decoding="async" onerror={() => (broken = true)} />
    {:else}
      <Icon name={isImage ? "image" : item.mime.startsWith("video/") ? "video" : "file"} size={16} />
    {/if}
  </span>
  <span class="body">
    <span class="label" class:opened>
      {#if opened}<Icon name="check" size={11} stroke={2.4} /> Opened on iPhone{:else}<Icon name="send" size={11} stroke={2} /> Sent to iPhone{/if}
    </span>
    <span class="name">{item.name}</span>
  </span>
  <span class="meta">{formatBytes(item.size)} · {timeLabel(item.createdAt)}</span>
</button>

<style>
  .sent {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    max-width: 100%;
    padding: 7px 12px 7px 7px;
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: inset 0 0 0 1px var(--line);
    text-align: left;
    transition: background var(--dur-fast) var(--ease-out);
  }
  .sent:hover {
    background: var(--surface-sunk);
  }
  .thumb {
    flex: none;
    width: 38px;
    height: 38px;
    border-radius: 10px;
    overflow: hidden;
    display: grid;
    place-items: center;
    color: var(--text-2);
    background: var(--surface-sunk);
  }
  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .body {
    display: grid;
    min-width: 0;
  }
  .label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: var(--text-xs);
    font-weight: 600;
    color: var(--accent);
  }
  .label.opened {
    color: var(--live);
  }
  .name {
    font-size: var(--text-sm);
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta {
    flex: none;
    align-self: flex-end;
    font-size: var(--text-xs);
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }
</style>
