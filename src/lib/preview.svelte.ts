import { convertFileSrc } from "@tauri-apps/api/core";
import type { Item } from "./api";
import { isPreviewable } from "./format";
import { heicPreview, isHeic } from "./heic";

/**
 * A drawable image URL for an item: the file itself for JPEG/PNG/GIF/WebP, or a
 * decoded preview for HEIC. Call during component setup.
 */
export function previewOf(getItem: () => Item) {
  let decoded = $state<string | null>(null);
  let failed = $state(false);

  $effect(() => {
    const item = getItem();
    decoded = null;
    failed = false;
    if (!isHeic(item)) return;
    let live = true;
    heicPreview(item.path!).then(
      (url) => live && (decoded = url),
      () => live && (failed = true),
    );
    return () => {
      live = false;
    };
  });

  return {
    get src(): string | null {
      const item = getItem();
      return isPreviewable(item) ? convertFileSrc(item.path!) : decoded;
    },
    /** A HEIC preview is still being made. */
    get loading(): boolean {
      return isHeic(getItem()) && !decoded && !failed;
    },
  };
}
