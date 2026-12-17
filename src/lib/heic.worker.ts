/// <reference lib="webworker" />
// Decodes HEIC/HEIF photos to small JPEG previews, off the UI thread.
// WebView2 (Windows) can't draw HEIC itself, and Chromium only allows compiling
// a wasm module this size synchronously inside a worker.
import libheif from "libheif-js/libheif-wasm/libheif-bundle.mjs";

type Request = { id: number; bytes: ArrayBuffer; maxSide: number };
type HeifImage = {
  get_width(): number;
  get_height(): number;
  is_primary(): boolean;
  display(target: ImageData, cb: (d: ImageData | null) => void): void;
  free(): void;
};

let lib: { HeifDecoder: new () => { decode(b: Uint8Array): HeifImage[] } } | null = null;

async function toJpeg(bytes: ArrayBuffer, maxSide: number): Promise<Blob> {
  const heif: NonNullable<typeof lib> = (lib ??= libheif());
  const images = new heif.HeifDecoder().decode(new Uint8Array(bytes));
  if (!images.length) throw new Error("Not a HEIC image");
  try {
    const image = images.find((i) => i.is_primary()) ?? images[0];
    const w = image.get_width();
    const h = image.get_height();
    const full = new OffscreenCanvas(w, h);
    const fctx = full.getContext("2d")!;
    const pixels = await new Promise<ImageData>((resolve, reject) =>
      image.display(fctx.createImageData(w, h), (d) => (d ? resolve(d) : reject(new Error("HEIC decode failed")))),
    );
    fctx.putImageData(pixels, 0, 0);
    const scale = Math.min(1, maxSide / Math.max(w, h));
    const small = new OffscreenCanvas(Math.max(1, Math.round(w * scale)), Math.max(1, Math.round(h * scale)));
    const sctx = small.getContext("2d")!;
    sctx.imageSmoothingQuality = "high";
    sctx.drawImage(full, 0, 0, small.width, small.height);
    return await small.convertToBlob({ type: "image/jpeg", quality: 0.85 });
  } finally {
    images.forEach((i) => i.free());
  }
}

self.onmessage = async (e: MessageEvent<Request>) => {
  const { id, bytes, maxSide } = e.data;
  try {
    self.postMessage({ id, blob: await toJpeg(bytes, maxSide) });
  } catch (err) {
    self.postMessage({ id, error: String(err) });
  }
};
