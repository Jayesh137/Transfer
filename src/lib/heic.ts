// Previews for HEIC/HEIF photos (the iPhone's default format).
// macOS draws them natively; Windows' WebView2 can't, so there we decode them
// with libheif (wasm, in a worker) into a small JPEG, one photo at a time.
import { convertFileSrc } from "@tauri-apps/api/core";
import type { Item } from "./api";

const HEIC = new Set(["image/heic", "image/heif"]);
const MAX_SIDE = 640; // enough for a 248px bubble on a 2x screen

export function isHeic(item: Item): boolean {
  return item.status === "ok" && !!item.path && HEIC.has(item.mime);
}

export type Deps = {
  /** Resolves true if the webview can draw `url` itself. */
  drawsNatively: (url: string) => Promise<boolean>;
  /** File bytes -> JPEG preview. */
  decode: (bytes: ArrayBuffer, maxSide: number) => Promise<Blob>;
  read: (url: string) => Promise<ArrayBuffer>;
  toUrl: (path: string) => string;
};

export function createPreviewer(deps: Deps) {
  const cache = new Map<string, Promise<string>>();
  let queue: Promise<unknown> = Promise.resolve();
  let native: Promise<boolean> | null = null; // probed once: it's a property of the webview

  async function make(path: string): Promise<string> {
    const url = deps.toUrl(path);
    native ??= deps.drawsNatively(url);
    if (await native) return url;
    // One at a time: a full iPhone photo needs ~50 MB while decoding.
    const run = queue.then(async () => URL.createObjectURL(await deps.decode(await deps.read(url), MAX_SIDE)));
    queue = run.catch(() => {});
    return run;
  }

  return function preview(path: string): Promise<string> {
    let p = cache.get(path);
    if (!p) {
      p = make(path);
      cache.set(path, p);
      p.catch(() => cache.delete(path)); // a later render may retry (e.g. file still being written)
    }
    return p;
  };
}

function drawsNatively(url: string): Promise<boolean> {
  return new Promise((resolve) => {
    const img = new Image();
    const done = (ok: boolean) => {
      img.onload = img.onerror = null;
      resolve(ok);
    };
    img.onload = () => done(img.naturalWidth > 0);
    img.onerror = () => done(false);
    setTimeout(() => done(false), 4000);
    img.src = url;
  });
}

let worker: Worker | null = null;
let nextId = 0;
const pending = new Map<number, { resolve: (b: Blob) => void; reject: (e: Error) => void }>();

function decodeInWorker(bytes: ArrayBuffer, maxSide: number): Promise<Blob> {
  if (!worker) {
    worker = new Worker(new URL("./heic.worker.ts", import.meta.url), { type: "module" });
    worker.onmessage = (e: MessageEvent<{ id: number; blob?: Blob; error?: string }>) => {
      const job = pending.get(e.data.id);
      pending.delete(e.data.id);
      if (e.data.blob) job?.resolve(e.data.blob);
      else job?.reject(new Error(e.data.error ?? "HEIC decode failed"));
    };
  }
  const id = nextId++;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    worker!.postMessage({ id, bytes, maxSide }, [bytes]);
  });
}

/** URL of a drawable preview for a HEIC file (cached per path). */
export const heicPreview = createPreviewer({
  drawsNatively,
  decode: decodeInWorker,
  read: async (url) => {
    const res = await fetch(url);
    if (!res.ok) throw new Error(`Couldn't read photo (${res.status})`);
    return res.arrayBuffer();
  },
  toUrl: convertFileSrc,
});
