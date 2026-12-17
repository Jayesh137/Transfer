// Drag files out of the window into Explorer/Finder/other apps (PRD L10).
import { startDrag } from "@crabnebula/tauri-plugin-drag";
import { resolveResource } from "@tauri-apps/api/path";

let fallbackIcon: Promise<string> | null = null;

export async function dragOut(paths: string[], previewPath?: string): Promise<void> {
  if (paths.length === 0) return;
  fallbackIcon ??= resolveResource("drag-icon.png").catch(() => "");
  const icon = previewPath ?? (await fallbackIcon);
  try {
    await startDrag({ item: paths, icon });
  } catch {
    /* dragging is a convenience; never break the UI over it */
  }
}
