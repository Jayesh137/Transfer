<script lang="ts">
  import { tick } from "svelte";
  import { app } from "../state.svelte";
  import { buildTimeline } from "../format";
  import { arrive, leave, reducedMotion } from "../motion";
  import Bubble from "./Bubble.svelte";
  import SentBubble from "./SentBubble.svelte";
  import PhotoStack from "./PhotoStack.svelte";
  import IncomingBubble from "./IncomingBubble.svelte";

  let scroller: HTMLDivElement;
  let now = $state(Date.now());
  const rows = $derived(buildTimeline(app.items, now));

  // Day labels roll over at midnight.
  $effect(() => {
    const t = setInterval(() => (now = Date.now()), 60_000);
    return () => clearInterval(t);
  });

  let pinned = true;
  function onScroll() {
    const el = scroller;
    pinned = el.scrollHeight - el.scrollTop - el.clientHeight < 120;
    if (el.scrollTop < 60) void loadEarlier();
  }

  let loadingEarlier = false;
  async function loadEarlier() {
    if (loadingEarlier || !app.hasMore) return;
    loadingEarlier = true;
    const before = scroller.scrollHeight;
    await app.loadMore();
    await tick();
    scroller.scrollTop += scroller.scrollHeight - before; // keep the view steady
    loadingEarlier = false;
  }

  // Follow new arrivals and incoming bubbles when the user is at the bottom.
  $effect.pre(() => {
    void app.items.length;
    void app.incoming.length;
    if (!scroller) return;
    const stick = pinned;
    void tick().then(() => {
      if (stick) scroller.scrollTo({ top: scroller.scrollHeight, behavior: reducedMotion() ? "auto" : "smooth" });
    });
  });

  // Start at the newest item.
  $effect(() => {
    if (app.loaded && scroller) scroller.scrollTop = scroller.scrollHeight;
  });
</script>

<div class="scroller" bind:this={scroller} onscroll={onScroll}>
  <ol class="timeline" aria-label="History">
    {#each rows as row (row.key)}
      {#if row.type === "day"}
        <li class="day" aria-hidden={false}><span>{row.label}</span></li>
      {:else if row.type === "stack"}
        <li class="row" in:arrive out:leave>
          <PhotoStack items={row.items} fresh={row.items.some((i) => app.fresh.has(i.id))} />
        </li>
      {:else if row.item.kind === "sent"}
        <li class="row out" in:arrive out:leave>
          <SentBubble item={row.item} />
        </li>
      {:else}
        <li class="row" class:wide={row.item.kind === "url" || row.item.kind === "text"} in:arrive out:leave>
          <Bubble item={row.item} fresh={app.fresh.has(row.item.id)} />
        </li>
      {/if}
    {/each}
    {#each app.incoming as upload (upload.id)}
      <li class="row" in:arrive out:leave><IncomingBubble {upload} /></li>
    {/each}
  </ol>
</div>

<style>
  .scroller {
    flex: 1;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 4px 14px 14px;
    scrollbar-gutter: stable;
    mask-image: linear-gradient(to bottom, transparent 0, black 14px, black calc(100% - 10px), transparent 100%);
  }
  .timeline {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-height: 100%;
    justify-content: flex-end;
  }
  .row {
    display: flex;
    justify-content: flex-end;
    max-width: 88%;
    margin-left: auto;
    min-width: 0;
  }
  /* Sent from this laptop: the other side of the conversation. */
  .row.out {
    justify-content: flex-start;
    margin-left: 0;
    margin-right: auto;
  }
  .row.wide {
    width: 88%;
  }
  .row > :global(*) {
    min-width: 0;
  }
  .day {
    display: flex;
    justify-content: center;
    margin: 10px 0 2px;
  }
  .day span {
    font-size: var(--text-xs);
    font-weight: 600;
    letter-spacing: 0.02em;
    color: var(--text-2);
    padding: 3px 10px;
    border-radius: var(--radius-pill);
    background: var(--surface-sunk);
  }
</style>
