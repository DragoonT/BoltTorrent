import { create } from "zustand";
import { L } from "./i18n";
import type { Api } from "./api/api";
import type {
  AppSettings,
  Category,
  DayTotal,
  EngineEvent,
  History,
  Kind,
  Snapshot,
  Source,
  Torrent,
  WindowShare,
} from "./api/types";

let api: Api;
export const setApi = (a: Api) => (api = a);
export const getApi = () => api;

const SPAN = 1800;

export interface Toast {
  id: number;
  text: string;
  tone: "info" | "ok" | "error";
  action?: { label: string; run: () => void };
  /** Seconds; 0 keeps it until closed. */
  ttl: number;
}

export type SortKey = "state" | "name" | "speed" | "size" | "progress" | "added" | "ratio";
export type ViewMode = "rows" | "table";
/** all, or one group of states */
export type Filter = "all" | "active" | "waiting" | "done" | "attention";

export interface Player {
  hash: string;
  index: number;
  name: string;
}

export interface Gate {
  kind: Kind;
  source: Source | null;
}

interface State {
  snap: Snapshot | null;
  history: History | null;
  events: EngineEvent[];
  eventsRev: number;
  daily: DayTotal[];
  app: AppSettings | null;

  mode: Kind;
  selected: Record<Kind, string | null>;
  details: string | null;
  /** The tab the details panel opens at next (the row menu asks for "options"). */
  detailsTab: string | null;
  search: string;
  brush: { from: number; to: number } | null;
  shares: WindowShare[] | null;
  gate: Gate | null;
  /** Dropped or passed files waiting for the add dialog, one after another. */
  inbox: Source[];
  settingsOpen: boolean;
  removing: string[] | null;
  /** Rows picked with Ctrl/Shift for an action on several at once. */
  picked: string[];
  filter: Record<Kind, Filter>;
  sort: Record<Kind, SortKey>;
  view: ViewMode;
  /** The side column in the table view, opened on demand. */
  sideOpen: boolean;
  logsOpen: boolean;
  rssOpen: boolean;
  searchOpen: boolean;
  createOpen: boolean;
  player: Player | null;
  addPeersFor: string | null;
  toasts: Toast[];
  maximized: boolean;

  setMode: (m: Kind) => void;
  select: (hash: string | null) => void;
  openDetails: (hash: string | null, tab?: string) => void;
  setSearch: (s: string) => void;
  setBrush: (b: { from: number; to: number } | null) => void;
  openGate: (g: Gate | null) => void;
  /** Files or links to add: the first opens the dialog, the rest wait their turn. */
  receive: (sources: Source[]) => void;
  openSettings: (open: boolean) => void;
  askRemove: (hash: string | string[] | null) => void;
  setPicked: (hashes: string[]) => void;
  setFilter: (f: Filter) => void;
  setSort: (k: SortKey) => void;
  setView: (v: ViewMode) => void;
  toggleSide: () => void;
  openLogs: (open: boolean) => void;
  openRss: (open: boolean) => void;
  openSearch: (open: boolean) => void;
  openCreate: (open: boolean) => void;
  play: (p: Player | null) => void;
  askAddPeers: (hash: string | null) => void;
  toast: (text: string, tone?: Toast["tone"], opts?: Partial<Pick<Toast, "action" | "ttl">>) => number;
  dismiss: (id: number) => void;
  setApp: (s: AppSettings) => void;
  setMaximized: (m: boolean) => void;
}

const savedMode = (localStorage.getItem("bolttorrent.mode") as Kind | null) ?? "air";
let toastId = 0;

export const useStore = create<State>((set, get) => ({
  snap: null,
  history: null,
  events: [],
  eventsRev: -1,
  daily: [],
  app: null,

  mode: savedMode === "intake" ? "intake" : "air",
  selected: { air: null, intake: null },
  details: null,
  detailsTab: null,
  search: "",
  brush: null,
  shares: null,
  gate: null,
  inbox: [],
  settingsOpen: false,
  removing: null,
  picked: [],
  filter: { air: "all", intake: "all" },
  sort: {
    air: (localStorage.getItem("bolttorrent.sort.air") as SortKey | null) ?? "state",
    intake: (localStorage.getItem("bolttorrent.sort.intake") as SortKey | null) ?? "state",
  },
  view: localStorage.getItem("bolttorrent.view") === "table" ? "table" : "rows",
  sideOpen: false,
  logsOpen: false,
  rssOpen: false,
  searchOpen: false,
  createOpen: false,
  player: null,
  addPeersFor: null,
  toasts: [],
  maximized: false,

  setMode: (m) => {
    localStorage.setItem("bolttorrent.mode", m);
    set({ mode: m, details: null, search: "", picked: [] });
  },
  select: (hash) => set((s) => ({ selected: { ...s.selected, [s.mode]: hash } })),
  openDetails: (hash, tab) =>
    set((s) => ({
      details: hash,
      detailsTab: tab ?? null,
      selected: hash ? { ...s.selected, [s.mode]: hash } : s.selected,
    })),
  setSearch: (search) => set({ search }),
  setBrush: (brush) => {
    set({ brush, shares: null });
    if (!brush) return;
    api.window(brush.from, brush.to).then(
      (shares) => {
        // drop a late answer for a band that was moved meanwhile
        if (get().brush === brush) set({ shares });
      },
      () => {},
    );
  },
  openGate: (gate) => {
    const { inbox, mode } = get();
    // closing the dialog opens the next waiting file, if any
    if (!gate && inbox.length) set({ gate: { kind: mode, source: inbox[0] }, inbox: inbox.slice(1) });
    else set({ gate });
  },
  receive: (sources) => {
    const { gate, inbox, mode } = get();
    if (sources.length === 0) return;
    if (gate) set({ inbox: [...inbox, ...sources] });
    else set({ gate: { kind: mode, source: sources[0] }, inbox: [...inbox, ...sources.slice(1)] });
  },
  openSettings: (settingsOpen) => set({ settingsOpen }),
  askRemove: (h) => set({ removing: h == null ? null : Array.isArray(h) ? h : [h] }),
  setPicked: (picked) => set({ picked }),
  setFilter: (f) => set((s) => ({ filter: { ...s.filter, [s.mode]: f }, picked: [] })),
  setSort: (k) =>
    set((s) => {
      localStorage.setItem(`bolttorrent.sort.${s.mode}`, k);
      return { sort: { ...s.sort, [s.mode]: k } };
    }),
  setView: (view) => {
    localStorage.setItem("bolttorrent.view", view);
    set({ view });
  },
  toggleSide: () => set((s) => ({ sideOpen: !s.sideOpen })),
  openLogs: (logsOpen) => set({ logsOpen }),
  openRss: (rssOpen) => set({ rssOpen }),
  openSearch: (searchOpen) => set({ searchOpen }),
  openCreate: (createOpen) => set({ createOpen }),
  play: (player) => set({ player }),
  askAddPeers: (addPeersFor) => set({ addPeersFor }),
  toast: (text, tone = "info", opts = {}) => {
    const id = ++toastId;
    const t: Toast = { id, text, tone, ttl: opts.ttl ?? (tone === "error" ? 0 : 4), action: opts.action };
    set((s) => {
      const all = [...s.toasts, t];
      // keep four; drop the oldest plain ones first, so a countdown with its Cancel stays
      while (all.length > 4) {
        const i = all.findIndex((x) => !x.action);
        all.splice(i < 0 ? 0 : i, 1);
      }
      return { toasts: all };
    });
    if (t.ttl > 0) setTimeout(() => get().dismiss(id), t.ttl * 1000);
    return id;
  },
  dismiss: (id) => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),
  setApp: (app) => set({ app }),
  setMaximized: (maximized) => set({ maximized }),
}));

/** Appends the snapshot's one-second sample to the local copy of the history. */
function withSample(h: History | null, s: Snapshot): History | null {
  const smp = s.sample;
  if (!h || !smp || smp.at_unix <= h.end_unix) return h;
  // no history yet: start from this second instead of padding half an hour with zeros
  if (h.up.length === 0) return { end_unix: smp.at_unix, up: [smp.up], down: [smp.down], disk: [smp.disk] };
  const gap = Math.min(SPAN, smp.at_unix - h.end_unix);
  const grow = (a: number[], v: number) => {
    const out = a.concat(new Array(gap - 1).fill(0), [v]);
    return out.length > SPAN ? out.slice(out.length - SPAN) : out;
  };
  return {
    end_unix: smp.at_unix,
    up: grow(h.up, smp.up),
    down: grow(h.down, smp.down),
    disk: grow(h.disk, smp.disk),
  };
}

/** Connects the store to the engine: first state, then a snapshot a second. */
export async function connect() {
  const st = useStore.setState;
  const report = (what: string) => (e: unknown) =>
    useStore.getState().toast(`${what}: ${errorText(e)}`, "error");

  const [snap, history, app] = await Promise.all([api.snapshot(), api.history(), api.appSettings()]);
  st({ snap, history, app });
  refreshEvents(snap.events_rev);
  api.daily().then((daily) => st({ daily }), report(L("Daily history", "история по дням")));

  api.onSnapshot((s) => {
    const prev = useStore.getState();
    st({ snap: s, history: withSample(prev.history, s) });
    if (s.events_rev !== prev.eventsRev) refreshEvents(s.events_rev);
  });
  setInterval(() => api.daily().then((daily) => st({ daily }), () => {}), 60_000);
  api.onMaximizedChange((m) => useStore.getState().setMaximized(m));
}

function refreshEvents(rev: number) {
  useStore.setState({ eventsRev: rev });
  api.events().then(
    (events) => useStore.setState({ events }),
    () => {},
  );
}

export function errorText(e: unknown): string {
  if (e instanceof Error) return e.message;
  if (typeof e === "string") return e;
  return String(e);
}

/** Runs an engine action and shows a toast when it fails. */
export async function act<T>(what: string, f: () => Promise<T>): Promise<T | undefined> {
  try {
    return await f();
  } catch (e) {
    // "Couldn't …: <cause>." and, where the cause is known, what to do about it
    const why = errorText(e).replace(/\.$/, "");
    const hint = /adapter|адаптер/i.test(why) ? L(" Wait for the adapter and try again.", " Дождитесь адаптера и повторите.") : "";
    useStore.getState().toast(`${what}: ${why}.${hint}`, "error");
    return undefined;
  }
}

/** One empty list for selectors: a new [] on every call would re-render forever. */
export const NO_CATEGORIES: Category[] = [];

export const torrentsOf = (snap: Snapshot | null, kind: Kind): Torrent[] =>
  snap ? snap.torrents.filter((t) => t.kind === kind) : [];
