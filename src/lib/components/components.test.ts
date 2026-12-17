import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen, fireEvent } from "@testing-library/svelte";
import type { Item } from "../api";

vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (p: string) => `asset://${p}`, invoke: vi.fn() }));
vi.mock("@crabnebula/tauri-plugin-drag", () => ({ startDrag: vi.fn() }));
vi.mock("@tauri-apps/api/path", () => ({ resolveResource: vi.fn(async () => "icon.png") }));
const apiMock = vi.hoisted(() => ({
  copyText: vi.fn(async () => {}),
  openUrl: vi.fn(async () => {}),
  openPath: vi.fn(async () => {}),
  revealPath: vi.fn(async () => {}),
}));
vi.mock("../api", () => ({ api: apiMock }));

import StatusPill from "./StatusPill.svelte";
import Bubble from "./Bubble.svelte";
import IncomingBubble from "./IncomingBubble.svelte";

function item(p: Partial<Item>): Item {
  return {
    id: "1",
    kind: "file",
    name: "report.pdf",
    path: "C:/Desktop/From iPhone/report.pdf",
    size: 2048,
    mime: "application/pdf",
    createdAt: Date.now(),
    batchId: null,
    status: "ok",
    text: null,
    ...p,
  };
}

beforeEach(() => vi.clearAllMocks());

describe("StatusPill", () => {
  it("shows the state in words and toggles on click", async () => {
    const onToggle = vi.fn();
    render(StatusPill, { receiving: true, onToggle });
    const btn = screen.getByRole("button", { name: /receiving/i });
    expect(btn).toHaveAttribute("aria-pressed", "true");
    await fireEvent.click(btn);
    expect(onToggle).toHaveBeenCalledOnce();
  });

  it("says Stopped when not receiving", () => {
    render(StatusPill, { receiving: false, onToggle: () => {} });
    expect(screen.getByText("Stopped")).toBeInTheDocument();
  });
});

describe("Bubble", () => {
  it("link: shows the domain and copies / opens without auto-opening", async () => {
    render(Bubble, { item: item({ kind: "url", name: "Link 1.txt", mime: "text/plain", text: "https://www.apple.com/iphone" }) });
    expect(screen.getByText("apple.com")).toBeInTheDocument();
    expect(apiMock.openUrl).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: /copy/i }));
    expect(apiMock.copyText).toHaveBeenCalledWith("https://www.apple.com/iphone");
    expect(await screen.findByText("Copied")).toBeInTheDocument();
    await fireEvent.click(screen.getByRole("button", { name: /open/i }));
    expect(apiMock.openUrl).toHaveBeenCalledWith("https://www.apple.com/iphone");
  });

  it("file: opens on click and reveals in folder", async () => {
    render(Bubble, { item: item({}) });
    await fireEvent.click(screen.getByRole("button", { name: "Open report.pdf" }));
    expect(apiMock.openPath).toHaveBeenCalledWith("C:/Desktop/From iPhone/report.pdf");
    await fireEvent.click(screen.getByRole("button", { name: "Show in folder" }));
    expect(apiMock.revealPath).toHaveBeenCalled();
    expect(screen.getByText(/2 KB/)).toBeInTheDocument();
  });

  it("failed: explains and suggests resending", () => {
    render(Bubble, { item: item({ kind: "failed", status: "failed", name: "trip.mov", path: null }) });
    expect(screen.getByText("trip.mov didn't finish")).toBeInTheDocument();
    expect(screen.getByText(/Send it again/)).toBeInTheDocument();
  });

  it("missing: says so and won't open", async () => {
    render(Bubble, { item: item({ status: "missing" }) });
    expect(screen.getByText("Moved or deleted")).toBeInTheDocument();
    await fireEvent.click(screen.getByRole("button", { name: /moved or deleted/i }));
    expect(apiMock.openPath).not.toHaveBeenCalled();
  });

  it("jpeg with a path renders as a photo preview", () => {
    render(Bubble, { item: item({ name: "a.jpg", mime: "image/jpeg", path: "C:/x/a.jpg" }) });
    expect(screen.getByRole("img", { name: "a.jpg" })).toHaveAttribute("src", "asset://C:/x/a.jpg");
  });
});

describe("IncomingBubble", () => {
  it("shows percent when the size is known", () => {
    render(IncomingBubble, { upload: { id: "u", name: "trip.mov", expected: 1000, bytes: 620, startedAt: 0 } });
    expect(screen.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "62");
    expect(screen.getByText(/62%/)).toBeInTheDocument();
  });

  it("shows bytes only when the size is unknown", () => {
    render(IncomingBubble, { upload: { id: "u", name: "x", expected: null, bytes: 2048, startedAt: 0 } });
    expect(screen.queryByText(/%/)).not.toBeInTheDocument();
    expect(screen.getByText("2 KB")).toBeInTheDocument();
  });
});
