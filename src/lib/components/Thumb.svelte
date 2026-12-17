<script lang="ts">
  import type { Item } from "../api";
  import { previewOf } from "../preview.svelte";
  import Icon from "./Icon.svelte";

  let { item }: { item: Item } = $props();
  const preview = previewOf(() => item);
</script>

{#if preview.src}
  <img src={preview.src} alt="" loading="lazy" decoding="async" />
{:else if preview.loading}
  <span class="loading" aria-label="Loading preview"></span>
{:else}
  <span class="placeholder"><Icon name="image" size={18} /><small>{item.name.split(".").pop()?.toUpperCase()}</small></span>
{/if}

<style>
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    transition: transform var(--dur) var(--ease-out);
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
  .loading {
    display: block;
    height: 100%;
    background: linear-gradient(100deg, transparent 30%, var(--accent-a09) 50%, transparent 70%) 0 0 / 200% 100%;
    animation: sweep 1.6s var(--ease-out) infinite;
  }
  @keyframes sweep {
    from {
      background-position: 100% 0;
    }
    to {
      background-position: -100% 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .loading {
      animation: none;
    }
  }
</style>
