<script lang="ts">
  import { check, type Update } from "@tauri-apps/plugin-updater";
  import { invoke } from "@tauri-apps/api/core";
  import Icon from "./Icon.svelte";

  // Checks GitHub Releases for a newer signed version shortly after launch.
  // Offline or no update: shows nothing.
  let update = $state<Update | null>(null);
  let phase = $state<"ready" | "downloading" | "failed">("ready");
  let problem = $state("");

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

  // Downloads, checks the signature, installs and reopens Transfer (Rust side).
  async function install() {
    if (!update) return;
    phase = "downloading";
    try {
      await invoke("install_update");
    } catch (e) {
      problem = String(e);
      phase = "failed";
    }
  }
</script>

{#if update}
  <div class="bar" role="status">
    <Icon name="arrowDown" size={14} stroke={2} />
    <span class="text">
      {#if phase === "downloading"}
        Updating to {update.version}… Transfer will reopen by itself.
      {:else if phase === "failed"}
        Couldn't update{problem ? `: ${problem}` : "."} Try again later.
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
