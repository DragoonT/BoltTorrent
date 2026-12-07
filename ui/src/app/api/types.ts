// The data the window gets from the engine. Field names follow the Rust side (serde), so the
// Tauri layer can pass the engine's own structs through without renaming.

export type Kind = "air" | "intake";
export type PauseReason = "manual" | "queue" | "ratio";
export type StateName =
  | "waiting_adapter"
  /** Intake only: its session on the regular network is not running yet. */
  | "waiting_network"
  | "checking"
  | "seeding"
  | "downloading"
  | "queued"
  | "paused"
  | "done"
  | "error";

/** What the biggest file of a torrent is, for the library tiles. */
export type ContentHint =
  | "video"
  | "audio"
  | "image"
  | "archive"
  | "disk"
  | "book"
  | "app"
  | "other";

export interface Tracker {
  /** Host only: the full URL carries a personal key. */
  host: string;
  seeders: number | null;
  leechers: number | null;
  last_ok_secs: number | null;
  next_announce_secs: number | null;
  error: string | null;
  contacted: boolean;
}

export interface Peer {
  /** Share of the pieces the peer has, 0..1. */
  progress: number | null;
  up_bps: number;
}

export interface Torrent {
  info_hash: string;
  name: string;
  kind: Kind;
  state: StateName;
  /** 0..1 while state is "checking". */
  check_fraction: number | null;
  total_bytes: number;
  /** Bytes of the chosen files (all of them for air). */
  selected_bytes: number;
  progress_bytes: number;
  uploaded_bytes: number;
  downloaded_bytes: number;
  up_bps: number;
  down_bps: number;
  eta_secs: number | null;
  seeders: number | null;
  leechers: number | null;
  peers_connected: number;
  peers: Peer[];
  folder: string;
  error: string | null;
  trackers: Tracker[];
  added_unix: number;
  finished: boolean;
  finished_unix: number | null;
  /** Place in the download queue, for unfinished intake torrents. */
  queue_pos: number | null;
  ratio_limit: number | null;
  pause_reason: PauseReason | null;
  first_copy_unix: number | null;
  content: ContentHint;
  /** Per-torrent caps, KiB/s and peers; null = only the global ones. */
  up_limit_kib: number | null;
  down_limit_kib: number | null;
  peer_limit: number | null;
  /** Stop seeding after this many minutes (Intake), whichever comes first with the ratio limit. */
  seed_time_limit_mins: number | null;
  seeding_secs: number;
  /** Ignores the download and seed queues until paused. */
  forced: boolean;
  category: string | null;
  tags: string[];
  /** The name the owner gave it in the list; `name` already shows it. */
  display_name: string | null;
  original_name: string;
  /** BEP 16: hand out one rare piece at a time while seeding. */
  super_seeding: boolean;
  /** HTTP web seeds (url-list) in the .torrent. */
  web_seeds: number;
}

export type Priority = "skip" | "normal" | "high";

export interface TorrentInfo {
  comment: string | null;
  created_by: string | null;
  creation_unix: number | null;
  piece_length: number;
  pieces: number;
  private: boolean;
}

/** A tracker of a torrent; a personal key in the URL is masked. */
export interface TrackerRow {
  index: number;
  url: string;
  tier: number;
}

export interface Category {
  name: string;
  folder: string | null;
}

export type Link =
  | { state: "starting"; reason: string }
  | { state: "waiting"; reason: string }
  | {
      state: "up";
      adapter: string;
      address: string;
      listen_port: number | null;
    };

/** Intake's session runs on the regular network, apart from the adapter. */
export type IntakeLink =
  | { state: "starting"; reason: string }
  | { state: "error"; reason: string }
  | { state: "up"; listen_port: number | null };

/** What set_network takes; Air accepts only dht and utp. */
export interface NetworkSettings {
  dht: boolean;
  utp: boolean;
  lsd: boolean;
  upnp: boolean;
}

export type SpeedMode = "full" | "quiet";

export interface EngineSettings {
  max_active_downloads: number;
  default_ratio_limit: number | null;
  speed_mode: SpeedMode;
  /** The upload cap of the quiet mode, bytes per second. */
  quiet_upload_bps: number;
  /** Caps of the full mode, KiB/s; null = no cap. The download cap always applies. */
  upload_limit_kib: number | null;
  download_limit_kib: number | null;
  /** Air's DHT and uTP, both through the adapter. */
  dht: boolean;
  utp: boolean;
  /** Intake's network features, on the regular network. */
  intake_dht: boolean;
  intake_utp: boolean;
  intake_lsd: boolean;
  intake_upnp: boolean;
  peer_limit_global: number | null;
  peer_limit_default: number | null;
  max_active_seeds: number | null;
  default_seed_time_mins: number | null;
  /** Finished Intake downloads move here. */
  move_completed_to: string | null;
  categories: Category[];
  /** An http(s) URL or a file of IP ranges; null = none. */
  blocklist: string | null;
  blocklist_count: number;
  banned: string[];
  /** socks5:// or socks5h:// for Intake only. */
  intake_proxy: string | null;
  /** Peer protocol encryption (MSE/PE) per tab. */
  air_encryption: Encryption;
  intake_encryption: Encryption;
  /** Ports kept across restarts (config.toml can fix them instead). */
  air_port: number | null;
  intake_port: number | null;
  /** null = follow Windows routing. */
  intake_adapter: string | null;
}

/** prefer: encrypted first, plain if refused; require: encrypted only; allow: plain first; off: never. */
export type Encryption = "prefer" | "require" | "allow" | "off";

export interface AirReach {
  incoming: number;
  /** The adapter's IPv4 is a private one (10/8, 172.16/12, 192.168/16, 100.64/10, 169.254/16). */
  private_address: boolean;
  up_since_unix: number | null;
}

/** A network adapter Intake can be bound to. */
export interface AdapterInfo {
  name: string;
  description: string;
  ipv4: string | null;
  up: boolean;
  /** Windows sends 0.0.0.0/0 through it. */
  default_route: boolean;
  /** Air's adapter or a tunnel (TUN, WireGuard, Tailscale…). */
  vpn: boolean;
}

/** Everything set_engine_options takes; all fields are sent every time. */
export interface EngineOptions {
  peerLimitGlobal: number | null;
  peerLimitDefault: number | null;
  maxActiveSeeds: number | null;
  defaultSeedTimeMins: number | null;
  moveCompletedTo: string | null;
  blocklist: string | null;
  intakeProxy: string | null;
}

/** Bytes moved during one second. */
export interface Sample {
  at_unix: number;
  up: number;
  down: number;
  disk: number;
}

export interface Snapshot {
  /** Air's adapter. */
  link: Link;
  intake_link: IntakeLink;
  /** Whether peers can reach Air: incoming connections since its session came up. */
  air_reach: AirReach;
  torrents: Torrent[];
  up_bps: number;
  down_bps: number;
  notice: string | null;
  settings: EngineSettings;
  sample: Sample | null;
  events_rev: number;
}

/** One value per second, oldest first; the last one is at end_unix. */
export interface History {
  end_unix: number;
  up: number[];
  down: number[];
  disk: number[];
}

export interface WindowShare {
  info_hash: string;
  name: string;
  up: number;
  down: number;
  peers_max: number;
}

export type EventKind =
  | "adapter_lost"
  | "adapter_back"
  | "port_fallback"
  | "tracker_error"
  | "check_done"
  | "download_done"
  | "first_copy"
  | "ratio_reached"
  | "added"
  | "removed"
  | "torrent_error"
  /** A tab's session could not start; it retries by itself. */
  | "session_error";

export interface EngineEvent {
  at_unix: number;
  kind: EventKind;
  info_hash: string | null;
  name: string | null;
  text: string;
  /** The tab an event belongs to; null for old entries and for events about the whole app. */
  scope: Kind | null;
}

export interface DayTotal {
  /** YYYY-MM-DD, local date. */
  date: string;
  up: number;
  down: number;
}

export interface FileRow {
  index: number;
  path: string[];
  length: number;
  have_bytes: number;
  included: boolean;
  priority: Priority;
}

export interface Haves {
  /** One bit per piece, most significant bit first. */
  bits: Uint8Array;
  pieces: number;
}

/** A .torrent on disk, a magnet link or an http(s) link to a .torrent (fetched through the adapter). */
export type Source = { file: string } | { magnet: string } | { url: string };

export interface PreviewFile {
  index: number;
  path: string[];
  length: number;
}

/** The result of checking a folder against a torrent before seeding it. */
export interface AirCheck {
  folder: string;
  files_total: number;
  files_found: number;
  missing: string[];
  wrong_size: string[];
}

export interface Preview {
  info_hash: string;
  name: string;
  total_bytes: number;
  private: boolean;
  tracker_hosts: string[];
  files: PreviewFile[];
  /** Set when this torrent is already in one of the lists. */
  already: Kind | null;
  air: AirCheck | null;
}

export interface AddRequest {
  source: Source;
  kind: Kind;
  folder: string;
  only_files: number[] | null;
  start_paused: boolean;
  ratio_limit: number | null;
}

export type AfterDone = "nothing" | "sleep" | "shutdown";
export type ThemePref = "system" | "dark" | "light";

/** Settings of the window itself, kept by the app next to the engine's data. */
export interface AppSettings {
  theme: ThemePref;
  after_done: AfterDone;
  download_dir: string;
  /** Adapter name from config.toml, read-only here. */
  interface: string;
  config_path: string;
  data_dir: string;
  /** Add every .torrent that appears in this folder to Intake. */
  watch_enabled: boolean;
  watch_dir: string;
  /** The local HTTP API on 127.0.0.1, like rqbit's. */
  api_enabled: boolean;
  api_port: number;
  /** error | warn | info | debug | trace */
  log_level: string;
  /** The close button hides the window to the tray. */
  tray: boolean;
  start_minimized: boolean;
  start_with_windows: boolean;
  notify_done: boolean;
  /** Runs when a download finishes: %N name, %F folder, %H info hash. */
  run_on_done: string | null;
  watch_dirs: string[];
  schedule: Schedule;
  rss_refresh_mins: number;
  /** A notification when Air stops because its adapter is gone. */
  notify_adapter: boolean;
}

/** Alternative speed limits inside a time window. */
export interface Schedule {
  enabled: boolean;
  /** "HH:MM" */
  from: string;
  to: string;
  /** 0 = Sunday */
  days: number[];
  up_kib: number | null;
  down_kib: number | null;
}

export interface RssFeed {
  id: string;
  url: string;
  name: string;
  enabled: boolean;
  last_unix: number | null;
  error: string | null;
  items: number;
}

export interface RssItem {
  id: string;
  feed_id: string;
  title: string;
  link: string;
  size: number | null;
  pub_unix: number | null;
  downloaded: boolean;
}

export interface RssRule {
  id: string;
  name: string;
  enabled: boolean;
  /** Empty = every feed. */
  feeds: string[];
  /** Words that must all appear, or /regex/. */
  must_contain: string;
  must_not_contain: string;
  category: string | null;
  folder: string | null;
  paused: boolean;
}

export interface Indexer {
  name: string;
  /** A Torznab API endpoint (Jackett, Prowlarr). */
  url: string;
  api_key: string;
  enabled: boolean;
}

export interface SearchResult {
  title: string;
  size: number | null;
  seeders: number | null;
  leechers: number | null;
  /** magnet: or an http(s) link to a .torrent */
  link: string;
  indexer: string;
  pub_unix: number | null;
  info_url: string | null;
}

export interface SearchResponse {
  results: SearchResult[];
  errors: { indexer: string; error: string }[];
}

export interface Associations {
  torrent: boolean;
  magnet: boolean;
}

/** One connected (or known) peer of a torrent, as rqbit counts it. */
export interface PeerDetail {
  addr: string;
  client: string | null;
  conn_kind: string | null;
  /** live | connecting | queued | dead | not_needed */
  state: string;
  progress: number | null;
  downloaded_bytes: number;
  uploaded_bytes: number;
  down_bps: number;
  up_bps: number;
  /** The connection is RC4-encrypted (MSE). */
  encrypted: boolean;
}

export interface ConnStat {
  attempts: number;
  successes: number;
  errors: number;
}

export interface SessionStats {
  uptime_secs: number;
  downloaded_bytes: number;
  uploaded_bytes: number;
  peers_live: number;
  peers_connecting: number;
  peers_queued: number;
  peers_seen: number;
  peers_dead: number;
  peers_not_needed: number;
  tcp: ConnStat;
  utp: ConnStat;
  blocked_incoming: number;
  blocked_outgoing: number;
  dht: { nodes: number; outstanding_requests: number } | null;
}

export interface CreateRequest {
  path: string;
  name: string | null;
  trackers: string[];
  private: boolean;
  piece_length: number | null;
  comment: string | null;
  output: string;
  seed: boolean;
}

export interface Created {
  info_hash: string;
  name: string;
  total_bytes: number;
  piece_length: number;
  pieces: number;
  file: string;
}

export type LogLevel = "ERROR" | "WARN" | "INFO" | "DEBUG" | "TRACE";

export interface LogLine {
  at_ms: number;
  level: LogLevel;
  target: string;
  text: string;
}
