import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Api, Unsubscribe } from "./api";
import type {
  AddRequest,
  AfterDone,
  AdapterInfo,
  AppSettings,
  Associations,
  Indexer,
  RssFeed,
  RssItem,
  RssRule,
  SearchResponse,
  TorrentInfo,
  TrackerRow,
  CreateRequest,
  Created,
  LogLine,
  PeerDetail,
  SessionStats,
  DayTotal,
  EngineEvent,
  FileRow,
  Haves,
  History,
  Preview,
  Snapshot,
  Source,
  SpeedMode,
  WindowShare,
} from "./types";

/** Starts an async subscription and returns a synchronous unsubscribe. */
function sub(start: Promise<() => void>): Unsubscribe {
  let stop: (() => void) | null = null;
  let cancelled = false;
  start.then((f) => {
    if (cancelled) f();
    else stop = f;
  });
  return () => {
    cancelled = true;
    stop?.();
  };
}

export function createTauri(): Api {
  const win = getCurrentWindow();
  return {
    demo: false,
    snapshot: () => invoke<Snapshot>("snapshot"),
    onSnapshot: (cb) => sub(listen<Snapshot>("snapshot", (e) => cb(e.payload))),
    history: () => invoke<History>("history"),
    window: (fromUnix, toUnix) => invoke<WindowShare[]>("window_shares", { fromUnix, toUnix }),
    events: () => invoke<EngineEvent[]>("events"),
    daily: () => invoke<DayTotal[]>("daily"),
    files: (hash) => invoke<FileRow[]>("files", { hash }),
    haves: async (hash): Promise<Haves> => {
      const r = await invoke<{ bits: number[]; pieces: number }>("haves", { hash });
      return { bits: Uint8Array.from(r.bits), pieces: r.pieces };
    },
    preview: (source: Source, airFolder, kind) => invoke<Preview>("preview", { source, airFolder, kind }),
    add: (req: AddRequest) => invoke<string>("add", { req }),
    setPaused: (hash, paused) => invoke("set_paused", { hash, paused }),
    recheck: (hash) => invoke("recheck", { hash }),
    remove: (hash, deleteFiles) => invoke("remove", { hash, deleteFiles }),
    setFiles: (hash, files) => invoke("set_files", { hash, files }),
    moveInQueue: (hash, pos) => invoke("move_in_queue", { hash, pos }),
    setRatio: (hash, ratio) => invoke("set_ratio", { hash, ratio }),
    setSpeedMode: (mode: SpeedMode) => invoke("set_speed_mode", { mode }),
    setMaxActive: (n) => invoke("set_max_active", { n }),
    setDefaultRatio: (ratio) => invoke("set_default_ratio", { ratio }),
    peers: (hash) => invoke<PeerDetail[]>("peers", { hash }),
    sessionStats: () => invoke<SessionStats>("session_stats"),
    setLimits: (uploadKib, downloadKib) => invoke("set_limits", { uploadKib, downloadKib }),
    setNetwork: (kind, net) => invoke("set_network", { kind, ...net }),
    addPeers: (hash, peers) => invoke<number>("add_peers", { hash, peers }),
    saveTorrent: (hash, name) => invoke<string | null>("save_torrent", { hash, name }),
    saveCachedTorrent: (infoHash, name) => invoke<string | null>("save_cached_torrent", { infoHash, name }),
    createTorrent: (req: CreateRequest) => invoke<Created>("create_torrent", { req }),
    createProgress: () => invoke<[number, number] | null>("create_progress"),
    pickFile: (start) => invoke<string | null>("pick_file", { start }),
    pickSaveTorrent: (defaultName) => invoke<string | null>("pick_save_torrent", { defaultName }),
    streamUrl: (hash, fileIndex) => invoke<string>("stream_url", { hash, fileIndex }),
    openInPlayer: (hash, fileIndex) => invoke("open_in_player", { hash, fileIndex }),
    logs: () => invoke<LogLine[]>("logs"),
    onLog: (cb) => sub(listen<LogLine[]>("log", (e) => cb(e.payload))),
    appSettings: () => invoke<AppSettings>("app_settings"),
    setAppSettings: (settings) => invoke("set_app_settings", { settings }),
    freeSpace: (path) => invoke<number | null>("free_space", { path }),
    pickTorrent: () => invoke<string | null>("pick_torrent"),
    pickFolder: (start) => invoke<string | null>("pick_folder", { start }),
    reveal: (path) => invoke("reveal", { path }),
    onDrop: (cb) =>
      sub(
        getCurrentWebview().onDragDropEvent((e) => {
          if (e.payload.type === "drop") cb(e.payload.paths);
        }),
      ),
    onOpen: (cb) => sub(listen<string[]>("open", (e) => cb(e.payload))),
    onAfterDone: (cb) =>
      sub(listen<{ action: AfterDone | "cancelled"; seconds: number }>("after-done", (e) => cb(e.payload))),
    cancelAfterDone: () => invoke("cancel_after_done"),
    setTorrentLimits: (hash, upKib, downKib, peerLimit) => invoke("set_torrent_limits", { hash, upKib, downKib, peerLimit }),
    setFilePriority: (hash, indices, priority) => invoke("set_file_priority", { hash, indices, priority }),
    trackers: (hash) => invoke<TrackerRow[]>("trackers", { hash }),
    addTrackers: (hash, urls) => invoke("add_trackers", { hash, urls }),
    removeTracker: (hash, index) => invoke("remove_tracker", { hash, index }),
    reannounce: (hash) => invoke("reannounce", { hash }),
    moveStorage: (hash, folder) => invoke("move_storage", { hash, folder }),
    setSeedLimits: (hash, ratio, seedTimeMins) => invoke("set_seed_limits", { hash, ratio, seedTimeMins }),
    setForced: (hash, forced) => invoke("set_forced", { hash, forced }),
    setTorrentMeta: (hash, name, category, tags) => invoke("set_torrent_meta", { hash, name, category, tags }),
    torrentInfo: (hash) => invoke<TorrentInfo>("torrent_info", { hash }),
    magnetLink: (hash) => invoke<string>("magnet_link", { hash }),
    setEngineOptions: (o) => invoke("set_engine_options", { ...o }),
    setCategories: (categories) => invoke("set_categories", { categories }),
    banPeer: (addr) => invoke("ban_peer", { addr }),
    unbanPeer: (ip) => invoke("unban_peer", { ip }),
    setEncryption: (kind, mode) => invoke("set_encryption", { kind, mode }),
    setSuperSeeding: (hash, on) => invoke("set_super_seeding", { hash, on }),
    setPorts: (air, intake) => invoke("set_ports", { air, intake }),
    adapters: () => invoke<AdapterInfo[]>("adapters"),
    setIntakeAdapter: (name) => invoke("set_intake_adapter", { name }),
    rssFeeds: () => invoke<RssFeed[]>("rss_feeds"),
    rssAddFeed: (url, name) => invoke<string>("rss_add_feed", { url, name }),
    rssRemoveFeed: (id) => invoke("rss_remove_feed", { id }),
    rssSetFeed: (id, name, enabled) => invoke("rss_set_feed", { id, name, enabled }),
    rssRefresh: (id) => invoke("rss_refresh", { id }),
    rssItems: (feedId) => invoke<RssItem[]>("rss_items", { feedId }),
    rssRules: () => invoke<RssRule[]>("rss_rules"),
    rssSetRules: (rules) => invoke("rss_set_rules", { rules }),
    rssTestRule: (rule) => invoke<string[]>("rss_test_rule", { rule }),
    onRssChanged: (cb) => sub(listen("rss-changed", () => cb())),
    indexers: () => invoke<Indexer[]>("indexers"),
    setIndexers: (indexers) => invoke("set_indexers", { indexers }),
    search: (query, category) => invoke<SearchResponse>("search", { query, category }),
    associations: () => invoke<Associations>("associations"),
    setAssociations: (a) => invoke("set_associations", { torrent: a.torrent, magnet: a.magnet }),
    pauseAll: () => invoke("pause_all"),
    resumeAll: () => invoke("resume_all"),
    windowMinimize: () => void win.minimize(),
    windowToggleMaximize: () => void win.toggleMaximize(),
    windowClose: () => void win.close(),
    onMaximizedChange: (cb) => {
      win.isMaximized().then(cb);
      return sub(win.onResized(() => void win.isMaximized().then(cb)));
    },
  };
}
