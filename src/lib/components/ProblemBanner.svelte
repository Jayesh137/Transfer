<script lang="ts">
  import type { Problem } from "../api";
  import { slide } from "../motion";
  import Icon from "./Icon.svelte";

  let {
    problem,
    error,
    onFix,
    onRetry,
  }: { problem: Problem | null; error: string | null; onFix: () => Promise<void>; onRetry: () => void } = $props();

  const COPY: Record<Problem, { title: string; hint: string; action?: "fix" | "retry" }> = {
    noNetwork: { title: "Not connected to a network", hint: "Join the same Wi-Fi as your iPhone." },
    portInUse: { title: "Another app is using Transfer's port", hint: "Close any other copy of Transfer, then try again.", action: "retry" },
    firewallRuleMissing: { title: "Windows Firewall may block your iPhone", hint: "Allow Transfer once and it'll work on every network.", action: "fix" },
    publicNetwork: { title: "This network is set to Public", hint: "Windows blocks your iPhone here until you allow Transfer.", action: "fix" },
    mdnsFailed: { title: "Your iPhone may not find this laptop by name", hint: "Pairing with the QR code still works." },
  };

  let busy = $state(false);
  const info = $derived(problem ? COPY[problem] : error ? { title: error, hint: "", action: "retry" as const } : null);

  async function act() {
    if (!info?.action) return;
    busy = true;
    try {
      if (info.action === "fix") await onFix();
      else onRetry();
    } finally {
      busy = false;
    }
  }
</script>

{#if info}
  <div class="banner" role="status" transition:slide={{ from: -8 }}>
    <span class="icon"><Icon name={problem === "noNetwork" ? "wifiOff" : "alert"} size={15} /></span>
    <div class="copy">
      <strong>{info.title}</strong>
      {#if info.hint}<span>{info.hint}</span>{/if}
    </div>
    {#if info.action}
      <button class="pill-btn" onclick={act} disabled={busy}>
        {info.action === "fix" ? (busy ? "Allowing…" : "Allow") : "Try again"}
      </button>
    {/if}
  </div>
{/if}

<style>
  .banner {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0 10px 6px;
    padding: 9px 10px 9px 12px;
    border-radius: var(--radius-md);
    background: var(--warn-soft);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--warn) 20%, transparent);
  }
  .icon {
    color: var(--warn);
    display: grid;
  }
  .copy {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    font-size: var(--text-sm);
    line-height: 1.3;
  }
  .copy strong {
    font-weight: 600;
  }
  .copy span {
    color: var(--text-2);
  }
  .pill-btn {
    flex-shrink: 0;
    background: var(--surface);
    box-shadow: var(--shadow-1);
  }
</style>
