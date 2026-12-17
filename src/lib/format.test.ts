import { describe, expect, it } from "vitest";
import { formatBytes, dayLabel, domainOf, kindOf, buildTimeline, isPreviewable } from "./format";
import type { Item } from "./api";

const DAY = 86_400_000;
// Wednesday 16 Dec 2026, 15:00 local
const NOW = new Date(2026, 11, 16, 15, 0).getTime();

function item(p: Partial<Item>): Item {
  return {
    id: Math.random().toString(36),
    kind: "file",
    name: "a.png",
    path: "C:/x/a.png",
    size: 1,
    mime: "image/png",
    createdAt: NOW,
    batchId: null,
    status: "ok",
    text: null,
    ...p,
  };
}

describe("formatBytes", () => {
  it("formats across units", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(1536)).toBe("1.5 KB");
    expect(formatBytes(12.34 * 1024 ** 2)).toBe("12.3 MB");
    expect(formatBytes(1.04 * 1024 ** 3)).toBe("1.04 GB");
  });
});

describe("dayLabel", () => {
  it("uses Today / Yesterday / weekday / date", () => {
    expect(dayLabel(NOW - 1000, NOW)).toBe("Today");
    expect(dayLabel(new Date(2026, 11, 15, 23, 59).getTime(), NOW)).toBe("Yesterday");
    expect(dayLabel(NOW - 3 * DAY, NOW)).toBe("Sunday");
    expect(dayLabel(new Date(2026, 10, 2).getTime(), NOW)).toBe("2 Nov");
    expect(dayLabel(new Date(2025, 10, 2).getTime(), NOW)).toBe("2 Nov 2025");
  });
});

describe("domainOf", () => {
  it("strips www and path", () => {
    expect(domainOf("https://www.apple.com/iphone/")).toBe("apple.com");
    expect(domainOf("not a url")).toBe("not a url");
  });
});

describe("kindOf / isPreviewable", () => {
  it("classifies items", () => {
    expect(kindOf(item({ mime: "image/heic" }))).toBe("image");
    expect(kindOf(item({ mime: "video/quicktime" }))).toBe("video");
    expect(kindOf(item({ mime: "application/pdf" }))).toBe("doc");
    expect(kindOf(item({ kind: "url" }))).toBe("link");
    expect(kindOf(item({ kind: "text" }))).toBe("text");
    expect(kindOf(item({ kind: "failed", status: "failed" }))).toBe("failed");
  });
  it("only previews formats the webview can draw", () => {
    expect(isPreviewable(item({ mime: "image/jpeg" }))).toBe(true);
    expect(isPreviewable(item({ mime: "image/heic" }))).toBe(false);
    expect(isPreviewable(item({ mime: "image/png", status: "missing" }))).toBe(false);
  });
});

describe("buildTimeline", () => {
  it("orders oldest first with day dividers", () => {
    const rows = buildTimeline(
      [item({ id: "b", createdAt: NOW }), item({ id: "a", createdAt: NOW - DAY })],
      NOW,
    );
    expect(rows.map((r) => (r.type === "day" ? r.label : r.type))).toEqual(["Yesterday", "single", "Today", "single"]);
  });

  it("stacks photos sent within 10 seconds of each other", () => {
    const rows = buildTimeline(
      [
        item({ id: "3", createdAt: NOW }),
        item({ id: "2", createdAt: NOW - 4000 }),
        item({ id: "1", createdAt: NOW - 8000 }),
        item({ id: "doc", mime: "application/pdf", createdAt: NOW - 60_000 }),
      ],
      NOW,
    );
    const stack = rows.find((r) => r.type === "stack");
    expect(stack && stack.type === "stack" && stack.items.map((i) => i.id)).toEqual(["1", "2", "3"]);
    expect(rows.filter((r) => r.type === "single")).toHaveLength(1);
  });
});
