import { SvelteSet } from "svelte/reactivity";
import { api, type Diagnosis, type Filter, type Item, type Status } from "./api";

export type Incoming = { id: string; name: string; expected: number | null; bytes: number; startedAt: number };

const PAGE = 100;

class AppStore {
  status = $state<Status | null>(null);
  /** Newest first. */
  items = $state<Item[]>([]);
  incoming = $state<Incoming[]>([]);
  filter = $state<Filter>("all");
  query = $state("");
  diagnosis = $state<Diagnosis>({ ok: true, problems: [] });
  hasMore = $state(true);
  loaded = $state(false);
  /** Short polite message for screen readers. */
  announcement = $state("");
  /** Items that arrived while the window was open (they get the arrival animation). */
  fresh = new SvelteSet<string>();

  get searching(): boolean {
    return this.query.trim().length > 0;
  }

  async init(): Promise<() => void> {
    const unlisten = await Promise.all([
      api.onStatus((s) => {
        const networkChanged = this.status?.address !== s.address;
        this.status = s;
        if (networkChanged) void this.recheck();
      }),
      api.onItem((item) => this.addItem(item)),
      api.onUploadStarted((u) => {
        this.incoming = [...this.incoming, { id: u.id, name: u.name, expected: u.expected, bytes: 0, startedAt: Date.now() }];
      }),
      api.onUploadProgress((p) => {
        this.incoming = this.incoming.map((i) => (i.id === p.id ? { ...i, bytes: p.bytes } : i));
      }),
      api.onUploadFailed((id) => {
        this.incoming = this.incoming.filter((i) => i.id !== id);
      }),
      api.onItemsRemoved((ids) => this.removeItems(ids)),
      api.onShareOpened((batch) => {
        this.items = this.items.map((i) => (i.kind === "sent" && i.batchId === batch ? { ...i, text: "opened" } : i));
        this.announcement = "Opened on your iPhone";
      }),
    ]);
    this.status = await api.getStatus();
    await this.reload();
    void this.recheck();
    return () => unlisten.forEach((u) => u());
  }

  /** Files deleted from the folder leave the timeline too. */
  removeItems(ids: string[]) {
    const gone = new Set(ids);
    this.items = this.items.filter((i) => !gone.has(i.id));
  }

  addItem(item: Item) {
    this.incoming = this.incoming.filter((i) => i.id !== item.id);
    this.fresh.add(item.id);
    if (!this.searching && matchesFilter(item, this.filter)) {
      this.items = [item, ...this.items.filter((i) => i.id !== item.id)];
    }
    this.announcement =
      item.kind === "failed"
        ? `${item.name} didn't finish`
        : item.kind === "sent"
          ? `Ready to send ${item.name} to iPhone`
          : `Received ${item.name}`;
  }

  /** Empties this laptop's history (both directions); files stay on disk. */
  async clearHistory() {
    await api.clearHistory();
    this.fresh.clear();
    await this.reload();
    this.announcement = "History cleared";
  }

  async reload() {
    const q = this.query.trim();
    const page = q ? await api.search(q) : await api.listItems(null, this.filter, PAGE);
    this.items = page;
    this.hasMore = !q && page.length === PAGE;
    this.loaded = true;
  }

  async loadMore() {
    if (!this.hasMore || this.searching) return;
    const oldest = this.items[this.items.length - 1];
    if (!oldest) return;
    const page = await api.listItems(oldest.createdAt, this.filter, PAGE);
    this.items = [...this.items, ...page];
    this.hasMore = page.length === PAGE;
  }

  async setFilter(f: Filter) {
    this.filter = f;
    await this.reload();
  }

  async toggleReceiving() {
    this.status = this.status?.receiving ? await api.stopReceiving() : await api.startReceiving();
    void this.recheck();
  }

  async recheck() {
    try {
      this.diagnosis = await api.diagnose();
    } catch {
      /* diagnostics are best-effort */
    }
  }
}

export function matchesFilter(item: Item, filter: Filter): boolean {
  switch (filter) {
    case "all":
      return true;
    case "photos":
      return item.kind === "file" && item.mime.startsWith("image/");
    case "videos":
      return item.kind === "file" && item.mime.startsWith("video/");
    case "docs":
      return item.kind === "file" && !item.mime.startsWith("image/") && !item.mime.startsWith("video/");
    case "text":
      return item.kind === "text" || item.kind === "url";
  }
}

export const app = new AppStore();
