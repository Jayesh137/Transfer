<script lang="ts">
  import type { Filter } from "../api";
  import { app } from "../state.svelte";
  import { slide } from "../motion";
  import Icon from "./Icon.svelte";

  let { onClose }: { onClose: () => void } = $props();

  const FILTERS: { id: Filter; label: string }[] = [
    { id: "all", label: "All" },
    { id: "photos", label: "Photos" },
    { id: "videos", label: "Videos" },
    { id: "docs", label: "Files" },
    { id: "text", label: "Text & links" },
  ];

  let timer: ReturnType<typeof setTimeout>;
  function onInput() {
    clearTimeout(timer);
    timer = setTimeout(() => app.reload(), 160);
  }
  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape") onClose();
  }
  function focus(node: HTMLInputElement) {
    node.focus();
  }
</script>

<div class="search" transition:slide={{ from: -6 }}>
  <label class="field">
    <Icon name="search" size={15} />
    <input
      use:focus
      bind:value={app.query}
      oninput={onInput}
      onkeydown={onKey}
      placeholder="Search names and text"
      aria-label="Search received items"
      spellcheck="false"
    />
  </label>
  <div class="chips" role="radiogroup" aria-label="Show">
    {#each FILTERS as f (f.id)}
      <button
        class="chip"
        role="radio"
        aria-checked={app.filter === f.id}
        class:on={app.filter === f.id}
        disabled={app.searching}
        onclick={() => app.setFilter(f.id)}>{f.label}</button
      >
    {/each}
  </div>
</div>

<style>
  .search {
    padding: 0 12px 8px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .field {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 34px;
    padding: 0 11px;
    border-radius: var(--radius-md);
    color: var(--text-2);
    background: var(--surface);
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .field:focus-within {
    box-shadow: inset 0 0 0 1px var(--accent), 0 0 0 3px var(--accent-soft);
  }
  input {
    flex: 1;
    border: 0;
    outline: none;
    background: transparent;
    font: inherit;
    font-size: 13.5px;
    color: var(--text);
    user-select: text;
  }
  input::placeholder {
    color: var(--text-3);
  }
  .chips {
    display: flex;
    gap: 5px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .chip {
    flex-shrink: 0;
    height: 26px;
    padding: 0 11px;
    border-radius: var(--radius-pill);
    font-size: var(--text-xs);
    font-weight: 550;
    color: var(--text-2);
    background: var(--surface-sunk);
    transition: background var(--dur-fast) var(--ease-out), color var(--dur-fast) var(--ease-out);
  }
  .chip:hover:not(:disabled) {
    color: var(--text);
  }
  .chip.on {
    color: var(--on-accent);
    background: var(--accent);
  }
  .chip:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
