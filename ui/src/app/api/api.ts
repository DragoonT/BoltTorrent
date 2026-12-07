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
  AdapterInfo,
  Associations,
  Category,
  Encryption,
  EngineOptions,
  Indexer,
  Kind,
  NetworkSettings,
  Priority,
  RssFeed,
  RssItem,
  RssRule,
  SearchResponse,
  TorrentInfo,
  TrackerRow,
  Preview,
  Snapshot,
  Source,
  SpeedMode,
  WindowShare,
} from "./types";

export type Unsubscribe = () => void;

/** Everything the window asks of the engine. Two implementations: Tauri and the demo. */
export interface Api {
  readonly demo: boolean;

  snapshot(): Promise<Snapshot>;
  /** Called about once a second with a fresh snapshot. */
  onSnapshot(cb: (s: Snapshot) => void): Unsubscribe;
  history(): Promise<History>;
  window(fromUnix: number, toUnix: number): Promise<WindowShare[]>;
  events(): Promise<EngineEvent[]>;
  daily(): Promise<DayTotal[]>;
  files(hash: string): Promise<FileRow[]>;
  haves(hash: string): Promise<Haves>;

  /** A link for Air is resolved through the adapter, one for Intake on the regular network. */
  preview(source: Source, airFolder: string | null, kind: Kind): Promise<Preview>;
  add(req: AddRequest): Promise<string>;
  setPaused(hash: string, paused: boolean): Promise<void>;
  recheck(hash: string): Promise<void>;
  remove(hash: string, deleteFiles: boolean): Promise<void>;
  setFiles(hash: string, files: number[]): Promise<void>;
  moveInQueue(hash: string, pos: number): Promise<void>;
  setRatio(hash: string, ratio: number | null): Promise<void>;
  setSpeedMode(mode: SpeedMode): Promise<void>;
  setMaxActive(n: number): Promise<void>;
  setDefaultRatio(ratio: number | null): Promise<void>;

  /** Full peer list of a torrent: address, client, TCP/uTP, state, traffic. */
  peers(hash: string): Promise<PeerDetail[]>;
  sessionStats(): Promise<SessionStats>;
  /** KiB/s; null = no cap. */
  setLimits(uploadKib: number | null, downloadKib: number | null): Promise<void>;
  /** LSD and UPnP exist only for Intake; Air refuses them. */
  setNetwork(kind: Kind, net: NetworkSettings): Promise<void>;
  /** "ip:port" per line; returns how many were accepted. */
  addPeers(hash: string, peers: string[]): Promise<number>;
  /** Asks where to save and copies the .torrent there. Null when cancelled. */
  saveTorrent(hash: string, name: string): Promise<string | null>;
  /** The same for a torrent seen only in a preview (magnet or link). */
  saveCachedTorrent(infoHash: string, name: string): Promise<string | null>;
  createTorrent(req: CreateRequest): Promise<Created>;
  /** [done, total] bytes while a .torrent is being created. */
  createProgress(): Promise<[number, number] | null>;
  pickFile(start: string | null): Promise<string | null>;
  pickSaveTorrent(defaultName: string): Promise<string | null>;
  /** An http://127.0.0.1 address the page can play; pieces are fetched first as needed. */
  streamUrl(hash: string, fileIndex: number): Promise<string>;
  /** Opens the file (or, without an index, a playlist of the torrent) in the default player. */
  openInPlayer(hash: string, fileIndex: number | null): Promise<void>;
  logs(): Promise<LogLine[]>;
  onLog(cb: (lines: LogLine[]) => void): Unsubscribe;

  appSettings(): Promise<AppSettings>;
  setAppSettings(s: AppSettings): Promise<void>;
  freeSpace(path: string): Promise<number | null>;
  pickTorrent(): Promise<string | null>;
  pickFolder(start: string | null): Promise<string | null>;
  /** Opens the folder (or selects the file) in Explorer. */
  reveal(path: string): Promise<void>;
  /** Files dropped on the window: called with their paths. */
  onDrop(cb: (paths: string[]) => void): Unsubscribe;
  /** Paths and magnet links passed on the command line of a second launch. */
  onOpen(cb: (items: string[]) => void): Unsubscribe;
  /** All downloads are done and the computer will sleep or shut down in `seconds`. */
  /** seconds 0 means the countdown was cancelled (a new download started). */
  onAfterDone(cb: (e: { action: AfterDone | "cancelled"; seconds: number }) => void): Unsubscribe;
  cancelAfterDone(): Promise<void>;

  // ---- per torrent -----------------------------------------------------------------------
  /** KiB/s and peers; null = no cap of its own. */
  setTorrentLimits(hash: string, upKib: number | null, downKib: number | null, peerLimit: number | null): Promise<void>;
  setFilePriority(hash: string, indices: number[], priority: Priority): Promise<void>;
  trackers(hash: string): Promise<TrackerRow[]>;
  addTrackers(hash: string, urls: string[]): Promise<void>;
  removeTracker(hash: string, index: number): Promise<void>;
  reannounce(hash: string): Promise<void>;
  /** Intake only: moves the files and carries on from the new folder. */
  moveStorage(hash: string, folder: string): Promise<void>;
  setSeedLimits(hash: string, ratio: number | null, seedTimeMins: number | null): Promise<void>;
  setForced(hash: string, forced: boolean): Promise<void>;
  setTorrentMeta(hash: string, name: string | null, category: string | null, tags: string[]): Promise<void>;
  torrentInfo(hash: string): Promise<TorrentInfo>;
  magnetLink(hash: string): Promise<string>;
  setEngineOptions(o: EngineOptions): Promise<void>;
  setCategories(categories: Category[]): Promise<void>;
  banPeer(addr: string): Promise<void>;
  /** Restarts that tab's session. */
  setEncryption(kind: Kind, mode: Encryption): Promise<void>;
  setSuperSeeding(hash: string, on: boolean): Promise<void>;
  /** A number fixes the port; null picks a new free one and keeps it. */
  setPorts(air: number | null, intake: number | null): Promise<void>;
  adapters(): Promise<AdapterInfo[]>;
  /** null = follow Windows routing. */
  setIntakeAdapter(name: string | null): Promise<void>;
  unbanPeer(ip: string): Promise<void>;

  // ---- automation ------------------------------------------------------------------------
  rssFeeds(): Promise<RssFeed[]>;
  rssAddFeed(url: string, name: string | null): Promise<string>;
  rssRemoveFeed(id: string): Promise<void>;
  rssSetFeed(id: string, name: string, enabled: boolean): Promise<void>;
  rssRefresh(id: string | null): Promise<void>;
  rssItems(feedId: string | null): Promise<RssItem[]>;
  rssRules(): Promise<RssRule[]>;
  rssSetRules(rules: RssRule[]): Promise<void>;
  /** Item ids the rule would take right now. */
  rssTestRule(rule: RssRule): Promise<string[]>;
  onRssChanged(cb: () => void): Unsubscribe;
  indexers(): Promise<Indexer[]>;
  setIndexers(indexers: Indexer[]): Promise<void>;
  search(query: string, category: string | null): Promise<SearchResponse>;
  associations(): Promise<Associations>;
  setAssociations(a: Associations): Promise<void>;
  pauseAll(): Promise<void>;
  resumeAll(): Promise<void>;

  windowMinimize(): void;
  windowToggleMaximize(): void;
  windowClose(): void;
  onMaximizedChange(cb: (maximized: boolean) => void): Unsubscribe;
}
