<script lang="ts">
  import { check, type Update } from "@tauri-apps/plugin-updater";
  import { relaunch } from "@tauri-apps/plugin-process";
  import Icon from "./Icon.svelte";

  // Checks GitHub Releases for a newer signed version shortly after launch.
  // Offline or no update: shows nothing.
  let update = $state<Update | null>(null);
  let phase = $state<"ready" | "downloading" | "failed">("ready");
  let got = $state(0);
  let total = $state(0);

  $effect(() => {
    const t = setTimeout(async () => {
      try {
        update = await check();
      } catch {
        /* offline or GitHub unreachable: try again next launch */
      }
    }, 4000);
    return () => clearTimeout(t);
  });

  async function install() {
    if (!update) return;
    phase = "downloading";
    try {
      await update.downloadAndInstall((e) => {
        if (e.event === "Started") total = e.data.contentLength ?? 0;
        else if (e.event === "Progress") got += e.data.chunkLength;
      });
      await relaunch();
    } catch {
      phase = "failed";
    }
  }

  const pct = $derived(total ? Math.min(100, Math.round((got / total) * 100)) : 0);
</script>

{#if update}
  <div class="bar" role="status">
    <Icon name="arrowDown" size={14} stroke={2} />
    <span class="text">
      {#if phase === "downloading"}
        Updating to {update.version}… {pct ? `${pct}%` : ""}
      {:else if phase === "failed"}
        Couldn't update. Check your internet and try again.
      {:else}
        Transfer {update.version} is ready
      {/if}
    </span>
    {#if phase !== "downloading"}
      <button class="pill-btn primary" onclick={install}>{phase === "failed" ? "Try again" : "Restart to update"}</button>
    {/if}
  </div>
{/if}

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 10px 8px;
    padding: 6px 6px 6px 12px;
    border-radius: var(--radius-pill);
    background: var(--accent-a09);
    color: var(--accent);
    font-size: var(--text-sm);
    flex-shrink: 0;
  }
  .text {
    flex: 1;
    min-width: 0;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }
</style>
