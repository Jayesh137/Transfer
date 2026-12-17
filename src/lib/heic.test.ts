import { describe, expect, it, vi } from "vitest";
import { createPreviewer, isHeic, type Deps } from "./heic";
import type { Item } from "./api";

function deps(over: Partial<Deps> = {}): Deps {
  return {
    drawsNatively: vi.fn(async () => false),
    decode: vi.fn(async () => new Blob(["jpg"])),
    read: vi.fn(async () => new ArrayBuffer(4)),
    toUrl: (p) => `asset://${p}`,
    ...over,
  };
}

describe("heic previews", () => {
  it("only HEIC/HEIF files that exist need decoding", () => {
    const base = { id: "1", kind: "file", name: "a", path: "C:/a", size: 1, createdAt: 0, batchId: null, status: "ok", text: null } as unknown as Item;
    expect(isHeic({ ...base, mime: "image/heic" })).toBe(true);
    expect(isHeic({ ...base, mime: "image/heif" })).toBe(true);
    expect(isHeic({ ...base, mime: "image/jpeg" })).toBe(false);
    expect(isHeic({ ...base, mime: "image/heic", status: "missing" })).toBe(false);
  });

  it("uses the file itself when the webview can draw HEIC (macOS)", async () => {
    const d = deps({ drawsNatively: vi.fn(async () => true) });
    expect(await createPreviewer(d)("/p/IMG_1.HEIC")).toBe("asset:///p/IMG_1.HEIC");
    expect(d.decode).not.toHaveBeenCalled();
  });

  it("decodes when it can't, once per file, probing the webview only once", async () => {
    const d = deps();
    const preview = createPreviewer(d);
    const [a, b] = await Promise.all([preview("/p/1.HEIC"), preview("/p/1.HEIC")]);
    await preview("/p/2.HEIC");
    expect(a).toBe(b);
    expect(a.startsWith("blob:")).toBe(true);
    expect(d.decode).toHaveBeenCalledTimes(2);
    expect(d.drawsNatively).toHaveBeenCalledTimes(1);
  });

  it("decodes one photo at a time", async () => {
    let active = 0;
    let peak = 0;
    const d = deps({
      decode: vi.fn(async () => {
        peak = Math.max(peak, ++active);
        await new Promise((r) => setTimeout(r, 5));
        active--;
        return new Blob(["jpg"]);
      }),
    });
    const preview = createPreviewer(d);
    await Promise.all(["/1", "/2", "/3"].map(preview));
    expect(peak).toBe(1);
  });

  it("a failed decode doesn't block the next photo and can be retried", async () => {
    const decode = vi.fn().mockRejectedValueOnce(new Error("bad")).mockResolvedValue(new Blob(["jpg"]));
    const preview = createPreviewer(deps({ decode }));
    await expect(preview("/bad")).rejects.toThrow("bad");
    await expect(preview("/good")).resolves.toMatch(/^blob:/);
    await expect(preview("/bad")).resolves.toMatch(/^blob:/);
  });
});
