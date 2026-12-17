<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "$lib/api";
  import { app } from "$lib/state.svelte";
  import TitleBar from "$lib/components/TitleBar.svelte";
  import ProblemBanner from "$lib/components/ProblemBanner.svelte";
  import SearchBar from "$lib/components/SearchBar.svelte";
  import Timeline from "$lib/components/Timeline.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import PairSheet from "$lib/components/PairSheet.svelte";
  import SendSheet from "$lib/components/SendSheet.svelte";
  import ClearSheet from "$lib/components/ClearSheet.svelte";
  import UpdateBar from "$lib/components/UpdateBar.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { isDraggingOut } from "$lib/drag";

  let searchOpen = $state(false);
  let pairOpen = $state(false);
  // Send to iPhone: null = closed; [] = opened from the button; paths = files dropped.
  let sendPaths = $state<string[] | null>(null);
  let dropping = $state(false);
  let clearOpen = $state(false);

  onMount(() => {
    let cleanup: (() => void) | undefined;
    app.init().then((c) => (cleanup = c));
    // Files dragged onto the window from Explorer/Finder go to the iPhone.
    let unDrop: (() => void) | undefined;
    getCurrentWebview()
      .onDragDropEvent((e) => {
        const p = e.payload;
        if (isDraggingOut()) return; // a photo dragged out of the timeline, not files coming in
        if (p.type === "enter" || p.type === "over") dropping = true;
        else if (p.type === "leave") dropping = false;
        else if (p.type === "drop") {
          dropping = false;
          if (p.paths.length) {
            pairOpen = false;
            sendPaths = [...p.paths];
          }
        }
      })
      .then((u) => (unDrop = u));
    return () => {
      cleanup?.();
      unDrop?.();
    };
  });

  function toggleSearch() {
    searchOpen = !searchOpen;
    if (!searchOpen && (app.query || app.filter !== "all")) {
      app.query = "";
      void app.setFilter("all");
    }
  }

  async function fix() {
    await api.fixFirewall();
    await app.recheck();
  }

  const receiving = $derived(app.status?.receiving ?? false);
  const empty = $derived(app.loaded && app.items.length === 0 && app.incoming.length === 0);
  const host = $derived(app.status?.address?.replace(/^http:\/\//, "") ?? "No network");
</script>

<svelte:window
  onkeydown={(e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
      e.preventDefault();
      if (!searchOpen) toggleSearch();
    }
  }}
/>

<div class="app" class:stopped={!receiving}>
  <TitleBar
    name={app.status?.name ?? ""}
    {receiving}
    {searchOpen}
    onToggleReceiving={() => app.toggleReceiving()}
    onToggleSearch={toggleSearch}
    onPair={() => (pairOpen = true)}
    onClear={() => (clearOpen = true)}
  />

  <ProblemBanner
    problem={app.diagnosis.problems[0] ?? null}
    error={app.status?.error ?? null}
    onFix={fix}
    onRetry={() => app.toggleReceiving()}
  />

  {#if searchOpen}<SearchBar onClose={toggleSearch} />{/if}

  {#if empty}
    <EmptyState searching={app.searching} {receiving} onPair={() => (pairOpen = true)} />
  {:else}
    <Timeline />
  {/if}

  <UpdateBar />

  <footer>
    <div class="left">
      <button class="folder" onclick={() => api.openFolder()} title="Open Documents › From iPhone">
        <Icon name="folder" size={14} /> From iPhone
      </button>
      <button class="folder" onclick={() => (sendPaths = [])} title="Send files from this laptop to your iPhone">
        <Icon name="send" size={14} /> Send to iPhone
      </button>
    </div>
    {#if receiving}
      <span class="addr" title="This laptop's address on the network">{host}</span>
    {:else}
      <button class="pill-btn primary start" onclick={() => app.toggleReceiving()}>
        <Icon name="power" size={13} /> Start receiving
      </button>
    {/if}
  </footer>

  {#if pairOpen}<PairSheet onClose={() => (pairOpen = false)} />{/if}
  {#if sendPaths !== null}
    {#key sendPaths}<SendSheet paths={sendPaths} onClose={() => (sendPaths = null)} />{/key}
  {/if}
  {#if clearOpen}<ClearSheet onClose={() => (clearOpen = false)} />{/if}
  {#if dropping}
    <div class="dropzone" aria-hidden="true">
      <Icon name="send" size={30} stroke={1.5} />
      <strong>Drop to send to iPhone</strong>
    </div>
  {/if}

  <div class="sr-only" role="status" aria-live="polite" aria-atomic="true">{app.announcement}</div>
</div>

<style>
  .app {
    position: relative;
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--tint);
    overflow: hidden;
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    height: 44px;
    padding: 0 10px 0 8px;
    flex-shrink: 0;
    border-top: 1px solid var(--line);
  }
  .folder {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    padding: 0 10px;
    border-radius: var(--radius-sm);
    font-size: var(--text-sm);
    font-weight: 550;
    color: var(--text-2);
    transition: background var(--dur-fast) var(--ease-out), color var(--dur-fast) var(--ease-out);
  }
  .folder:hover {
    background: var(--surface-sunk);
    color: var(--text);
  }
  .left {
    display: flex;
    gap: 2px;
    min-width: 0;
  }
  /* Shown while files are dragged over the window. */
  .dropzone {
    position: absolute;
    inset: 8px;
    z-index: 20;
    display: grid;
    place-items: center;
    align-content: center;
    gap: 10px;
    border-radius: 18px;
    border: 2px dashed var(--accent);
    background: var(--sheet);
    color: var(--accent);
    font-size: var(--text-md, 15px);
    pointer-events: none;
  }
  .addr {
    font-size: var(--text-xs);
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
    user-select: text;
  }
  .stopped :global(.scroller) {
    opacity: 0.72;
    transition: opacity var(--dur) var(--ease-out);
  }
</style>
