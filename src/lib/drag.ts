// Drag files out of the window into Explorer/Finder/other apps (PRD L10).
import { startDrag } from "@crabnebula/tauri-plugin-drag";
import { resolveResource } from "@tauri-apps/api/path";

let fallbackIcon: Promise<string> | null = null;

// True while a drag that started in this window is under way, so the window
// doesn't treat its own drag as files dropped on it for the iPhone.
let outgoing = false;
export const isDraggingOut = () => outgoing;

export async function dragOut(paths: string[], previewPath?: string): Promise<void> {
  if (paths.length === 0) return;
  outgoing = true;
  fallbackIcon ??= resolveResource("drag-icon.png").catch(() => "");
  const icon = previewPath ?? (await fallbackIcon);
  try {
    await startDrag({ item: paths, icon });
  } catch {
    /* dragging is a convenience; never break the UI over it */
  } finally {
    setTimeout(() => (outgoing = false), 400);
  }
}
