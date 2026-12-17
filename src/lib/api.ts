// Typed wrappers around the Rust commands and events (architecture §4.7, §2b).
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Status = {
  receiving: boolean;
  name: string;
  address: string | null;
  port: number;
  qrSvg: string | null;
  folder: string;
  error: string | null;
};

export type Item = {
  id: string;
  /** "sent" = sent from this laptop to the iPhone; the rest arrived from it. */
  kind: "file" | "text" | "url" | "failed" | "sent";
  name: string;
  path: string | null;
  size: number;
  mime: string;
  createdAt: number;
  batchId: string | null;
  status: "ok" | "failed" | "missing";
  text: string | null;
};

export type Filter = "all" | "photos" | "videos" | "docs" | "text";

export type Problem = "noNetwork" | "portInUse" | "firewallRuleMissing" | "publicNetwork" | "mdnsFailed";
export type Diagnosis = { ok: boolean; problems: Problem[] };

export type UploadStarted = { type: "started"; id: string; name: string; expected: number | null };
export type UploadProgress = { type: "progress"; id: string; bytes: number };

export const api = {
  getStatus: () => invoke<Status>("get_status"),
  startReceiving: () => invoke<Status>("start_receiving"),
  stopReceiving: () => invoke<Status>("stop_receiving"),
  getToken: () => invoke<string>("get_token"),
  pairQr: () => invoke<string | null>("pair_qr"),
  setPairing: (open: boolean) => invoke<void>("set_pairing", { open }),
  clearHistory: () => invoke<void>("clear_history"),
  shareToPhone: (paths: string[]) => invoke<PhoneShare>("share_to_phone", { paths }),
  pickFiles: async (): Promise<string[]> => {
    const picked = await openDialog({ multiple: true, directory: false, title: "Send to iPhone" });
    return picked == null ? [] : Array.isArray(picked) ? picked : [picked];
  },
  /** Resolves to the other laptop's name; rejects with a plain-English message. */
  linkLaptops: () => invoke<string>("link_laptops"),
  listItems: (before: number | null, filter: Filter, limit = 100) =>
    invoke<Item[]>("list_items", { before, filter, limit }),
  search: (q: string) => invoke<Item[]>("search", { q }),
  openPath: (path: string) => invoke<void>("open_path", { path }),
  revealPath: (path: string) => invoke<void>("reveal_path", { path }),
  openFolder: () => invoke<void>("open_folder"),
  openUrl: (url: string) => invoke<void>("open_url", { url }),
  copyText: (text: string) => invoke<void>("copy_text", { text }),
  diagnose: () => invoke<Diagnosis>("diagnose"),
  fixFirewall: () => invoke<void>("fix_firewall"),

  onStatus: (cb: (s: Status) => void): Promise<UnlistenFn> => listen<Status>("status-changed", (e) => cb(e.payload)),
  onItem: (cb: (i: Item) => void): Promise<UnlistenFn> => listen<Item>("item-added", (e) => cb(e.payload)),
  onUploadStarted: (cb: (u: UploadStarted) => void): Promise<UnlistenFn> =>
    listen<UploadStarted>("upload-started", (e) => cb(e.payload)),
  onUploadProgress: (cb: (u: UploadProgress) => void): Promise<UnlistenFn> =>
    listen<UploadProgress>("upload-progress", (e) => cb(e.payload)),
  onShareOpened: (cb: (batchId: string) => void): Promise<UnlistenFn> =>
    listen<string>("share-opened", (e) => cb(e.payload)),
  onItemsRemoved: (cb: (ids: string[]) => void): Promise<UnlistenFn> =>
    listen<string[]>("items-removed", (e) => cb(e.payload)),
  onUploadFailed: (cb: (id: string) => void): Promise<UnlistenFn> =>
    listen<string>("upload-failed", (e) => cb(e.payload)),
};

export type PhoneShare = { id: string; url: string; qrSvg: string; files: { name: string; size: number }[] };
