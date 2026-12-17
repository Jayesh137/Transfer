import type { Item } from "./api";

const UNITS = ["B", "KB", "MB", "GB", "TB"];

export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  let v = n;
  let u = 0;
  while (v >= 1024 && u < UNITS.length - 1) {
    v /= 1024;
    u++;
  }
  const digits = u >= 3 ? 2 : 1;
  return `${Number(v.toFixed(digits))} ${UNITS[u]}`;
}

const DAY = 86_400_000;
const WEEKDAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

function startOfDay(ms: number): number {
  const d = new Date(ms);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
}

export function dayLabel(ms: number, now: number): string {
  const diff = Math.round((startOfDay(now) - startOfDay(ms)) / DAY);
  const d = new Date(ms);
  if (diff <= 0) return "Today";
  if (diff === 1) return "Yesterday";
  if (diff < 7) return WEEKDAYS[d.getDay()];
  const base = `${d.getDate()} ${MONTHS[d.getMonth()]}`;
  return d.getFullYear() === new Date(now).getFullYear() ? base : `${base} ${d.getFullYear()}`;
}

export function timeLabel(ms: number): string {
  return new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
}

export function domainOf(url: string): string {
  try {
    return new URL(url.trim()).hostname.replace(/^www\./, "");
  } catch {
    return url;
  }
}

export type Kind = "image" | "video" | "doc" | "link" | "text" | "failed";

export function kindOf(item: Item): Kind {
  if (item.kind === "failed") return "failed";
  if (item.kind === "url") return "link";
  if (item.kind === "text") return "text";
  if (item.mime.startsWith("image/")) return "image";
  if (item.mime.startsWith("video/")) return "video";
  return "doc";
}

const DRAWABLE = new Set(["image/jpeg", "image/png", "image/gif", "image/webp"]);

/** True when the webview can render the file itself (HEIC can't in WebView2). */
export function isPreviewable(item: Item): boolean {
  return item.status === "ok" && !!item.path && DRAWABLE.has(item.mime);
}

export type Row =
  | { type: "day"; key: string; label: string }
  | { type: "single"; key: string; item: Item }
  | { type: "stack"; key: string; items: Item[] };

const STACK_GAP_MS = 10_000;

/** Oldest-first rows with day dividers; photos sent within 10 s of each other form one stack. */
export function buildTimeline(itemsNewestFirst: Item[], now: number): Row[] {
  const rows: Row[] = [];
  let lastDay = "";
  let stack: Item[] = [];

  const flush = () => {
    if (stack.length === 1) rows.push({ type: "single", key: stack[0].id, item: stack[0] });
    else if (stack.length > 1) rows.push({ type: "stack", key: stack.map((i) => i.id).join("+"), items: stack });
    stack = [];
  };

  for (const item of [...itemsNewestFirst].reverse()) {
    const label = dayLabel(item.createdAt, now);
    if (label !== lastDay) {
      flush();
      rows.push({ type: "day", key: `day-${label}-${item.createdAt}`, label });
      lastDay = label;
    }
    const isPhoto = item.kind === "file" && kindOf(item) === "image" && item.status === "ok";
    const prev = stack[stack.length - 1];
    if (isPhoto && prev && item.createdAt - prev.createdAt <= STACK_GAP_MS) {
      stack.push(item);
    } else {
      flush();
      if (isPhoto) stack = [item];
      else rows.push({ type: "single", key: item.id, item });
    }
  }
  flush();
  return rows;
}
