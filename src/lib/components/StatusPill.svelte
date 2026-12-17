<script lang="ts">
  let { receiving, onToggle }: { receiving: boolean; onToggle: () => void } = $props();
</script>

<button
  class="pill"
  class:live={receiving}
  onclick={onToggle}
  aria-pressed={receiving}
  title={receiving ? "Receiving — click to stop" : "Stopped — click to start"}
>
  <span class="dot" aria-hidden="true"></span>
  <span class="label">{receiving ? "Receiving" : "Stopped"}</span>
</button>

<style>
  .pill {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 26px;
    padding: 0 11px 0 9px;
    border-radius: var(--radius-pill);
    font-size: var(--text-xs);
    font-weight: 600;
    letter-spacing: 0.01em;
    color: var(--text-2);
    background: var(--surface-sunk);
    box-shadow: inset 0 0 0 1px var(--line);
    transition: background var(--dur) var(--ease-out), color var(--dur) var(--ease-out);
  }
  .pill:hover {
    background: var(--line-strong);
  }
  .pill.live {
    color: var(--live);
    background: color-mix(in srgb, var(--live) 11%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--live) 22%, transparent);
  }
  .dot {
    position: relative;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--text-3);
  }
  .live .dot {
    background: var(--live);
  }
  /* A slow breath, not a blink. Turned off by reduced motion (app.css). */
  .live .dot::after {
    content: "";
    position: absolute;
    inset: -4px;
    border-radius: 50%;
    background: var(--live);
    opacity: 0;
    animation: breathe 2.8s var(--ease-out) infinite;
  }
  @keyframes breathe {
    0% {
      transform: scale(0.4);
      opacity: 0.45;
    }
    70%,
    100% {
      transform: scale(1.4);
      opacity: 0;
    }
  }
</style>
