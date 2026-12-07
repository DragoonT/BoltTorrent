import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Api, Unsubscribe } from "./api";
import type {
  AddRequest,
  AfterDone,
  AppSettings,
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
    windowMinimize: () => void win.minimize(),
    windowToggleMaximize: () => void win.toggleMaximize(),
    windowClose: () => void win.close(),
    onMaximizedChange: (cb) => {
      win.isMaximized().then(cb);
      return sub(win.onResized(() => void win.isMaximized().then(cb)));
    },
  };
}
