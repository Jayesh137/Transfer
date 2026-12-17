<script lang="ts">
  import type { Incoming } from "../state.svelte";
  import { formatBytes } from "../format";

  let { upload }: { upload: Incoming } = $props();

  const R = 11;
  const C = 2 * Math.PI * R;
  const fraction = $derived(upload.expected ? Math.min(upload.bytes / upload.expected, 1) : null);
  const percent = $derived(fraction === null ? null : Math.round(fraction * 100));
  const detail = $derived(
    upload.expected ? `${formatBytes(upload.bytes)} of ${formatBytes(upload.expected)}` : formatBytes(upload.bytes),
  );
</script>

<div class="incoming" role="progressbar" aria-label={`Receiving ${upload.name}`} aria-valuemin="0" aria-valuemax="100" aria-valuenow={percent ?? undefined}>
  <svg class="ring" class:spin={fraction === null} width="30" height="30" viewBox="0 0 30 30" aria-hidden="true">
    <circle cx="15" cy="15" r={R} class="track" />
    <circle
      cx="15"
      cy="15"
      r={R}
      class="fill"
      stroke-dasharray={C}
      stroke-dashoffset={fraction === null ? C * 0.72 : C * (1 - fraction)}
    />
  </svg>
  <div class="body">
    <span class="name">{upload.name}</span>
    <span class="detail">{percent !== null ? `${percent}% · ` : ""}{detail}</span>
  </div>
  <span class="shimmer" aria-hidden="true"></span>
</div>

<style>
  .incoming {
    position: relative;
    display: flex;
    align-items: center;
    gap: 11px;
    width: 100%;
    padding: 9px 12px 9px 9px;
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow-1), inset 0 0 0 1px color-mix(in srgb, var(--accent) 30%, transparent);
    overflow: hidden;
  }
  .ring {
    flex-shrink: 0;
    transform: rotate(-90deg);
    margin: 4px;
  }
  .ring.spin {
    animation: spin 1.1s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(270deg);
    }
  }
  circle {
    fill: none;
    stroke-width: 3;
  }
  .track {
    stroke: var(--accent-soft);
  }
  .fill {
    stroke: var(--accent);
    stroke-linecap: round;
    transition: stroke-dashoffset 260ms linear;
  }
  .body {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .name {
    font-weight: 550;
    font-size: 13.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .detail {
    font-size: var(--text-xs);
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }
  /* A soft light sweep shows the transfer is alive between progress ticks. */
  .shimmer {
    position: absolute;
    inset: 0;
    background: linear-gradient(100deg, transparent 30%, color-mix(in srgb, var(--accent) 9%, transparent) 50%, transparent 70%);
    transform: translateX(-100%);
    animation: sweep 1.8s var(--ease-out) infinite;
    pointer-events: none;
  }
  @keyframes sweep {
    to {
      transform: translateX(100%);
    }
  }
</style>
