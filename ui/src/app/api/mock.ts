// A pretend engine for working on the window in a plain browser and for screenshots. It moves
// like the real one: speeds drift, downloads finish, the queue advances, the adapter can drop.
//
// Scenario is read from the address: #scenario=normal|lost|empty|starting

import type { Api, Unsubscribe } from "./api";
import type {
  AddRequest,
  AppSettings,
  CreateRequest,
  Created,
  LogLine,
  PeerDetail,
  SessionStats,
  ContentHint,
  DayTotal,
  EngineEvent,
  EngineSettings,
  EventKind,
  FileRow,
  Haves,
  History,
  IntakeLink,
  Kind,
  Link,
  NetworkSettings,
  Peer,
  Preview,
  Snapshot,
  Source,
  SpeedMode,
  Torrent,
  Tracker,
  WindowShare,
} from "./types";

const GB = 1024 ** 3;
const MB = 1024 ** 2;
const SPAN = 1800;

function rng(seed: number) {
  return () => {
    seed |= 0;
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const rand = rng(20261207);

function params(): URLSearchParams {
  return new URLSearchParams(location.hash.replace(/^#/, ""));
}

interface MockFile {
  path: string[];
  length: number;
}

interface MockTorrent extends Torrent {
  files: MockFile[];
  only: Set<number> | null;
  /** Target speeds the live values drift around. */
  upBase: number;
  downBase: number;
  pieces: number;
  hist: { up: number[]; down: number[]; peers: number[] };
}

const hostsPublic = ["tracker.opentrackr.org", "open.stealth.si", "tracker.torrent.eu.org"];
const hostsPrivate = ["bt.t-example.org", "bt2.t-example.org", "retracker.local"];

function trackersFor(priv: boolean, n: number, broken = false): Tracker[] {
  const hosts = priv ? hostsPrivate : hostsPublic;
  return hosts.slice(0, n).map((host, i) => {
    if (host === "retracker.local" || (broken && i === 0))
      return {
        host,
        seeders: null,
        leechers: null,
        last_ok_secs: null,
        next_announce_secs: 900 - Math.floor(rand() * 600),
        error:
          host === "retracker.local"
            ? "retracker.local: no such host (normal outside the ISP's network)"
            : "tracker timed out after 20 s",
        contacted: true,
      };
    return {
      host,
      seeders: 4 + Math.floor(rand() * 60),
      leechers: Math.floor(rand() * 18),
      last_ok_secs: Math.floor(rand() * 1500),
      next_announce_secs: 60 + Math.floor(rand() * 1700),
      error: null,
      contacted: true,
    };
  });
}

function peersFor(n: number, upTotal: number): Peer[] {
  const out: Peer[] = [];
  let left = upTotal;
  for (let i = 0; i < n; i++) {
    const share = i === n - 1 ? left : Math.floor(left * (0.3 + rand() * 0.4));
    left -= share;
    out.push({ progress: Math.min(0.99, rand() * 0.95), up_bps: Math.max(0, share) });
  }
  return out.sort((a, b) => b.up_bps - a.up_bps);
}

function filesFor(name: string, total: number, content: ContentHint): MockFile[] {
  const ext =
    content === "video"
      ? "mkv"
      : content === "audio"
        ? "flac"
        : content === "image"
          ? "cr3"
          : content === "disk"
            ? "iso"
            : content === "book"
              ? "pdf"
              : "zip";
  if (content === "disk" && total < 7 * GB)
    return [{ path: [`${name.replace(/\s+/g, "-").toLowerCase()}.iso`], length: total }];
  const n = content === "image" ? 24 : content === "audio" ? 14 : 8;
  const files: MockFile[] = [];
  let left = total;
  for (let i = 0; i < n; i++) {
    const len = i === n - 1 ? left : Math.floor((total / n) * (0.6 + rand() * 0.8));
    left -= len;
    const dir =
      content === "image" ? String(2019 + (i % 5)) : content === "audio" ? "CD" + (1 + (i % 2)) : "";
    const file = `${String(i + 1).padStart(2, "0")} — part ${i + 1}.${ext}`;
    files.push({ path: dir ? [name, dir, file] : [name, file], length: Math.max(len, 1) });
  }
  files.push({ path: [name, "readme.txt"], length: 2400 });
  return files;
}

let hashN = 0;
function hash(): string {
  hashN += 1;
  let h = "";
  for (let i = 0; i < 40; i++) h += "0123456789abcdef"[Math.floor(rand() * 16)];
  return h.slice(0, 38) + String(hashN).padStart(2, "0");
}

interface Seed {
  name: string;
  kind: Kind;
  size: number;
  content: ContentHint;
  priv?: boolean;
  /** Air: copies given away; intake: share downloaded. */
  amount: number;
  up?: number;
  down?: number;
  state?: Torrent["state"];
  ratio?: number | null;
  queue?: number;
  pause?: Torrent["pause_reason"];
  error?: string;
  peers?: number;
  folder: string;
  agoDays: number;
  finishedAgo?: number;
}

const DL = "D:\\Downloads";
const seeds: Seed[] = [
  { name: "Blender Open Movies 4K", kind: "air", size: 64.0 * GB, content: "video", amount: 3.6, up: 1.9 * MB, peers: 5, folder: "E:\\Video\\Blender Open Movies 4K", agoDays: 210 },
  { name: "MIT 18.01 Calculus lectures, 2024", kind: "air", size: 23.4 * GB, content: "video", priv: true, amount: 1.4, up: 0.9 * MB, peers: 3, folder: "E:\\Study\\Calculus 2024", agoDays: 95 },
  { name: "Photo archive 2019–2023 (RAW)", kind: "air", size: 182 * GB, content: "image", priv: true, amount: 0.38, up: 0.6 * MB, peers: 2, folder: "F:\\Photos\\Archive", agoDays: 40 },
  { name: "Ubuntu 24.04.1 Desktop amd64", kind: "air", size: 5.8 * GB, content: "disk", amount: 12.2, up: 0.31 * MB, peers: 4, folder: "E:\\ISO", agoDays: 300 },
  { name: "Moby-Dick, audiobook (LibriVox)", kind: "air", size: 1.1 * GB, content: "audio", priv: true, amount: 0.6, up: 0, peers: 0, folder: "E:\\Books\\Audio", agoDays: 12 },
  { name: "Debian 12.8 DVD 1–3", kind: "air", size: 11.9 * GB, content: "disk", amount: 1.02, up: 0.12 * MB, peers: 1, folder: "E:\\ISO\\Debian", agoDays: 3 },
  { name: "Live recordings, 2025", kind: "air", size: 7.6 * GB, content: "audio", priv: true, amount: 0, state: "checking", folder: "E:\\Music\\Live", agoDays: 0 },
  { name: "Shareware games", kind: "air", size: 2.4 * GB, content: "archive", amount: 0.2, state: "error", error: "3 files are missing in E:\\Games\\DOS: KEEN4.EXE, KEEN4.CK4, …", folder: "E:\\Games\\DOS", agoDays: 60 },

  { name: "Arch Linux 2026.12.01", kind: "intake", size: 1.3 * GB, content: "disk", amount: 0.64, down: 4.8 * MB, up: 0.2 * MB, queue: 0, peers: 22, folder: DL, agoDays: 0, ratio: 2 },
  { name: "OpenStreetMap — Europe extract", kind: "intake", size: 3.9 * GB, content: "archive", amount: 0.22, down: 2.1 * MB, up: 0.05 * MB, queue: 1, peers: 9, folder: DL, agoDays: 0, ratio: 2 },
  { name: "Kdenlive — editing lessons", kind: "intake", size: 6.2 * GB, content: "video", amount: 0.07, down: 1.2 * MB, queue: 2, peers: 6, folder: DL, agoDays: 0, ratio: 2 },
  { name: "Fedora Workstation 43 Live", kind: "intake", size: 2.4 * GB, content: "disk", amount: 0, state: "queued", queue: 3, pause: "queue", folder: DL, agoDays: 0, ratio: 2 },
  { name: "Freesound — nature sounds", kind: "intake", size: 0.9 * GB, content: "audio", amount: 0.41, state: "paused", queue: 4, pause: "manual", folder: DL, agoDays: 1, ratio: 2 },
  { name: "Sintel 4K", kind: "intake", size: 4.4 * GB, content: "video", amount: 1, up: 0.7 * MB, state: "seeding", folder: DL, agoDays: 2, ratio: 2, finishedAgo: 3600 * 20, peers: 3 },
  { name: "Big Buck Bunny 60fps", kind: "intake", size: 0.85 * GB, content: "video", amount: 1, state: "done", pause: "ratio", folder: DL, agoDays: 4, ratio: 2, finishedAgo: 3600 * 70 },
  { name: "Godot 4.5 — demo projects", kind: "intake", size: 1.7 * GB, content: "app", amount: 1, up: 0.25 * MB, state: "seeding", folder: DL, agoDays: 0, ratio: 2, finishedAgo: 300, peers: 2 },
];

function makeTorrent(s: Seed, now: number): MockTorrent {
  const files = filesFor(s.name, s.size, s.content);
  const total = files.reduce((a, f) => a + f.length, 0);
  const intake = s.kind === "intake";
  const progress = intake && s.amount < 1 ? Math.floor(total * s.amount) : total;
  const uploaded = intake
    ? s.state === "done"
      ? total * 2
      : s.finishedAgo
        ? total * (s.finishedAgo > 3000 ? 0.71 : 0.08)
        : Math.floor(progress * 0.05)
    : Math.floor(total * s.amount);
  const state: Torrent["state"] =
    s.state ?? (intake ? (s.amount >= 1 ? "seeding" : "downloading") : "seeding");
  const peersN = s.peers ?? 0;
  const up = state === "seeding" || state === "downloading" ? (s.up ?? 0) : 0;
  return {
    info_hash: hash(),
    name: s.name,
    kind: s.kind,
    state,
    check_fraction: state === "checking" ? 0.42 : null,
    total_bytes: total,
    selected_bytes: total,
    progress_bytes: state === "checking" ? Math.floor(total * 0.42) : progress,
    uploaded_bytes: uploaded,
    downloaded_bytes: intake ? progress : 0,
    up_bps: up,
    down_bps: state === "downloading" ? (s.down ?? 0) : 0,
    eta_secs: null,
    seeders: s.priv ? 3 + Math.floor(rand() * 20) : 20 + Math.floor(rand() * 400),
    leechers: Math.floor(rand() * 30),
    peers_connected: peersN,
    peers: peersFor(peersN, up),
    folder: intake ? `${s.folder}\\${s.name}` : s.folder,
    error: s.error ?? null,
    trackers: trackersFor(!!s.priv, s.priv ? 3 : 3, s.state === "error"),
    added_unix: now - s.agoDays * 86400 - 3600,
    finished: intake && s.amount >= 1,
    finished_unix: s.finishedAgo != null ? now - s.finishedAgo : null,
    queue_pos: intake && s.amount < 1 ? (s.queue ?? 0) : null,
    ratio_limit: intake ? (s.ratio ?? 2) : null,
    pause_reason: s.pause ?? null,
    first_copy_unix: !intake && s.amount >= 1 ? now - 86400 * 2 : null,
    content: s.content,
    files,
    only: null,
    upBase: s.up ?? 0,
    downBase: s.down ?? 0,
    pieces: Math.max(64, Math.min(4000, Math.round(total / (4 * MB)))),
    hist: { up: [], down: [], peers: [] },
  };
}

function smooth(n: number, scale: number, phase: number): number[] {
  // a slow random walk with a couple of waves: looks like a real day of seeding
  const out: number[] = [];
  let v = 0.6;
  for (let i = 0; i < n; i++) {
    v += (rand() - 0.5) * 0.05;
    v = Math.max(0.45, Math.min(1.05, v));
    const wave = 0.75 + 0.25 * Math.sin(i / 180 + phase) + 0.12 * Math.sin(i / 37 + phase * 2);
    const burst = rand() < 0.004 ? 0.6 : 0;
    out.push(Math.max(0, scale * (v * wave + burst) * (0.92 + rand() * 0.16)));
  }
  return out;
}

class MockEngine implements Api {
  readonly demo = true;
  private scenario = params().get("scenario") ?? "normal";
  private now = Math.floor(Date.now() / 1000);
  private torrents: MockTorrent[] = [];
  private link: Link;
  // Intake runs on the regular network: the adapter coming and going never touches it
  private intakeLink: IntakeLink = { state: "up", listen_port: 6881 };
  private hist: History;
  private log: EngineEvent[] = [];
  private eventsRev = 1;
  private days: DayTotal[] = [];
  private settings: EngineSettings = {
    max_active_downloads: 3,
    default_ratio_limit: 2,
    speed_mode: "full",
    quiet_upload_bps: 256 * 1024,
    upload_limit_kib: null,
    download_limit_kib: null,
    dht: false,
    utp: false,
    intake_dht: true,
    intake_utp: false,
    intake_lsd: true,
    intake_upnp: true,
  };
  private app: AppSettings = {
    theme: (params().get("theme") as AppSettings["theme"]) ?? "system",
    after_done: "nothing",
    download_dir: DL,
    interface: "TorrentVPN",
    config_path: "C:\\Users\\you\\AppData\\Roaming\\bolttorrent\\config.toml",
    data_dir: "C:\\Users\\you\\AppData\\Roaming\\bolttorrent",
    watch_enabled: false,
    watch_dir: "D:\\Torrents\\New",
    api_enabled: false,
    api_port: 3030,
    log_level: "info",
  };
  private started = Math.floor(Date.now() / 1000);
  private sessUp = 6.2 * GB;
  private sessDown = 9.8 * GB;
  private logLines: LogLine[] = [];
  private logSubs = new Set<(l: LogLine[]) => void>();
  private creating: { done: number; total: number } | null = null;
  private subs = new Set<(s: Snapshot) => void>();
  private lostSince: number | null = null;
  private previews = new Map<string, MockTorrent>();

  constructor() {
    const now = this.now;
    this.link = { state: "up", adapter: "TorrentVPN", address: "10.8.0.6", listen_port: 51413 };
    if (this.scenario !== "empty") this.torrents = seeds.map((s) => makeTorrent(s, now));
    if (this.scenario === "lost") {
      this.link = { state: "waiting", reason: "TorrentVPN adapter not found" };
      this.lostSince = now - 95;
    }
    if (this.scenario === "starting")
      this.link = { state: "starting", reason: "Checking the adapter…" };

    // 30 minutes of history, with the adapter gone for 40 seconds 14 minutes ago
    // the made-up past ends where the live numbers start, so the graph has no jump at "now"
    const running = (t: MockTorrent) => t.state === "seeding" || t.state === "downloading";
    const upNow = this.torrents.reduce((a, t) => a + (running(t) ? t.upBase : 0), 0);
    const downNow = this.torrents.reduce((a, t) => a + (t.state === "downloading" ? t.downBase : 0), 0);
    const fit = (a: number[], target: number) => {
      const tail = a.slice(-90).reduce((x, y) => x + y, 0) / 90 || 1;
      return a.map((v) => (v * target) / tail);
    };
    const up = fit(smooth(SPAN, MB, 0.4), upNow);
    const down = fit(
      smooth(SPAN, MB, 2.1).map((v, i) => (i < 260 ? v * 0.2 : v)),
      downNow,
    );
    const lostAt = SPAN - 840;
    for (let i = lostAt; i < lostAt + 40; i++) up[i] *= 0.08;
    for (let i = lostAt + 40; i < lostAt + 70; i++) up[i] *= 0.08 + (0.92 * (i - lostAt - 40)) / 30;
    if (this.scenario === "lost") for (let i = SPAN - 95; i < SPAN; i++) up[i] *= 0.08;
    const disk = down.map((_, i) => (i < 3 ? 0 : down[i - 3] * (0.9 + rand() * 0.15)));
    this.hist = { end_unix: now, up, down, disk };

    // per torrent: shares of the total that follow their speeds
    const ups = this.torrents.map((t) => t.upBase);
    const downs = this.torrents.map((t) => t.downBase);
    const upSum = ups.reduce((a, b) => a + b, 0) || 1;
    const downSum = downs.reduce((a, b) => a + b, 0) || 1;
    this.torrents.forEach((t, k) => {
      t.hist.up = up.map((v) => (v * ups[k]) / upSum);
      t.hist.down = down.map((v) => (v * downs[k]) / downSum);
      t.hist.peers = up.map(() => t.peers_connected);
    });

    if (this.scenario !== "empty") {
      const at = (ago: number) => now - ago;
      const tName = (n: string) => this.torrents.find((t) => t.name.startsWith(n));
      const ev = (ago: number, kind: EventKind, text: string, t?: MockTorrent, scope: Kind | null = t?.kind ?? "air") =>
        this.log.push({
          at_unix: at(ago),
          kind,
          info_hash: t?.info_hash ?? null,
          name: t?.name ?? null,
          text,
          scope,
        });
      ev(1650, "first_copy", "Uploaded one full copy", tName("Debian"));
      ev(840, "adapter_lost", "TorrentVPN adapter disappeared, all traffic stopped");
      ev(800, "adapter_back", "Adapter available again");
      ev(799, "port_fallback", "Port 51413 is reserved by Windows or in use; using 50122 until the next restart");
      ev(420, "tracker_error", "bt.t-example.org · tracker timed out after 20 s", tName("MIT"));
      ev(300, "download_done", "Download complete", tName("Godot"));
      ev(120, "ratio_reached", "Ratio limit reached", tName("Big Buck"));
      ev(40, "check_done", "File check started", tName("Live recordings"));
      if (this.scenario === "lost")
        ev(95, "adapter_lost", "TorrentVPN adapter disappeared, all traffic stopped");
      this.log.sort((a, b) => b.at_unix - a.at_unix);
    }

    // 16 weeks of daily totals
    const today = new Date();
    for (let d = 7 * 17; d >= 0; d--) {
      const date = new Date(today.getFullYear(), today.getMonth(), today.getDate() - d);
      const weekend = date.getDay() === 0 || date.getDay() === 6;
      const off = this.scenario === "empty" || rand() < 0.06;
      const base = off ? 0 : (weekend ? 34 : 18) * GB * (0.25 + rand() * 1.1);
      this.days.push({
        date: ymd(date),
        up: Math.floor(base),
        down: Math.floor(base * (0.3 + rand() * 0.8)),
      });
    }
    if (this.scenario !== "empty") this.days[this.days.length - 1].up = 18.4 * GB;

    const t0 = Date.now() - 60_000;
    [
      ["INFO", "bolttorrent_app", "BoltTorrent 2.0.0, data in C:\\Users\\you\\AppData\\Roaming\\bolttorrent"],
      ["INFO", "bolttorrent_core::engine", "TorrentVPN adapter found: 10.8.0.6"],
      ["INFO", "librqbit::session", "listening on 10.8.0.6:51413 (TCP)"],
      ["WARN", "bolttorrent_core::engine", "Port 51413 is reserved by Windows or in use; using 50122 until the next restart"],
      ["INFO", "librqbit::torrent_state", "Blender Open Movies 4K: fastresume check, 0 pieces to recheck"],
      ["INFO", "tracker_comms", "tracker.opentrackr.org: 53 seeders, 2 leechers, next announce in 30 min"],
      ["WARN", "tracker_comms", "bt.t-example.org: tracker timed out after 20 s"],
      ["ERROR", "bolttorrent_core::engine", "Shareware games: 3 files are missing in E:\\Games\\DOS"],
    ].forEach(([level, target, text], i) =>
      this.logLines.push({ at_ms: t0 + i * 3500, level: level as LogLine["level"], target, text }),
    );
    setInterval(() => this.tick(), 1000);
  }

  // ---- simulation -------------------------------------------------------------------------

  private up(): boolean {
    return this.link.state === "up";
  }

  /** Whether a torrent's session is running: Air needs the adapter, Intake only the regular network. */
  private live(t: { kind: Kind }): boolean {
    return t.kind === "air" ? this.up() : this.intakeLink.state === "up";
  }

  private tick() {
    this.now += 1;
    let upAll = 0;
    let downAll = 0;
    let active = 0;
    const queue = this.torrents
      .filter((t) => t.kind === "intake" && !t.finished)
      .sort((a, b) => (a.queue_pos ?? 0) - (b.queue_pos ?? 0));
    for (const t of queue) {
      if (t.pause_reason === "manual") continue;
      if (active < this.settings.max_active_downloads) {
        if (t.state === "queued") {
          t.state = "downloading";
          t.pause_reason = null;
          t.downBase = (1 + rand() * 4) * MB;
          t.peers_connected = 4 + Math.floor(rand() * 10);
        }
        active += 1;
      } else if (t.state === "downloading") {
        t.state = "queued";
        t.pause_reason = "queue";
      }
    }
    const quietCap = this.settings.speed_mode === "quiet" ? this.settings.quiet_upload_bps : Infinity;
    const seedersUp = this.torrents.filter(
      (t) => t.state === "seeding" || t.state === "downloading",
    );
    const upWanted = seedersUp.reduce((a, t) => a + t.upBase, 0) || 1;
    const upScale = Math.min(1, quietCap / upWanted);

    for (const t of this.torrents) {
      const on = this.live(t);
      const running = on && (t.state === "seeding" || t.state === "downloading");
      const drift = 0.85 + rand() * 0.3;
      t.up_bps = running ? Math.floor(t.upBase * drift * upScale) : 0;
      t.down_bps = on && t.state === "downloading" ? Math.floor(t.downBase * drift) : 0;
      if (t.state === "checking" && on) {
        t.check_fraction = Math.min(1, (t.check_fraction ?? 0) + 0.004);
        t.progress_bytes = Math.floor(t.total_bytes * (t.check_fraction ?? 0));
        if ((t.check_fraction ?? 0) >= 1) {
          t.state = "seeding";
          t.check_fraction = null;
          t.upBase = 0.4 * MB;
          this.event("check_done", "File check complete", t);
        }
      }
      t.uploaded_bytes += t.up_bps;
      if (t.down_bps) {
        const need = t.selected_bytes - t.progress_bytes;
        const got = Math.min(need, t.down_bps);
        t.progress_bytes += got;
        t.downloaded_bytes += got;
        t.eta_secs = Math.ceil((t.selected_bytes - t.progress_bytes) / Math.max(1, t.down_bps));
        if (t.progress_bytes >= t.selected_bytes) {
          t.finished = true;
          t.finished_unix = this.now;
          t.queue_pos = null;
          t.state = "seeding";
          t.down_bps = 0;
          t.eta_secs = null;
          t.upBase = 0.3 * MB;
          this.event("download_done", "Download complete", t);
        }
      } else t.eta_secs = null;
      if (
        t.kind === "intake" &&
        t.finished &&
        t.state === "seeding" &&
        t.ratio_limit != null &&
        t.uploaded_bytes >= t.ratio_limit * t.selected_bytes
      ) {
        t.state = "done";
        t.pause_reason = "ratio";
        this.event("ratio_reached", "Ratio limit reached", t);
      }
      if (t.kind === "air" && !t.first_copy_unix && t.uploaded_bytes >= t.total_bytes) {
        t.first_copy_unix = this.now;
        this.event("first_copy", "Uploaded one full copy", t);
      }
      t.peers = running ? peersFor(t.peers_connected, t.up_bps) : [];
      for (const tr of t.trackers)
        if (tr.next_announce_secs != null)
          tr.next_announce_secs = tr.next_announce_secs > 0 ? tr.next_announce_secs - 1 : 1800;
      upAll += t.up_bps;
      downAll += t.down_bps;
      push(t.hist.up, t.up_bps);
      push(t.hist.down, t.down_bps);
      push(t.hist.peers, running ? t.peers_connected : 0);
    }
    if (this.torrents.length === 0) {
      upAll = 0;
      downAll = 0;
    }
    this.sessUp += upAll;
    this.sessDown += downAll;
    if (rand() < 0.35) this.addLog(pickLog());
    const prevDown = this.hist.down[this.hist.down.length - 1] ?? 0;
    push(this.hist.up, upAll);
    push(this.hist.down, downAll);
    push(this.hist.disk, Math.floor(prevDown * (0.92 + rand() * 0.1)));
    this.hist.end_unix = this.now;
    const today = this.days[this.days.length - 1];
    if (today) {
      today.up += upAll;
      today.down += downAll;
    }
    this.emit();
  }

  private event(kind: EventKind, text: string, t?: Torrent, scope: Kind | null = t?.kind ?? "air") {
    this.log.unshift({
      at_unix: this.now,
      kind,
      info_hash: t?.info_hash ?? null,
      name: t?.name ?? null,
      text,
      scope,
    });
    this.eventsRev += 1;
  }

  private snap(): Snapshot {
    const last = this.hist.up.length - 1;
    return {
      link: this.link,
      intake_link: this.intakeLink,
      torrents: this.torrents.map((t) => {
        const s = strip(t);
        if (!this.live(t) && ["seeding", "downloading", "checking"].includes(s.state))
          s.state = t.kind === "air" ? "waiting_adapter" : "waiting_network";
        return s;
      }),
      up_bps: this.torrents.reduce((a, t) => a + t.up_bps, 0),
      down_bps: this.torrents.reduce((a, t) => a + t.down_bps, 0),
      notice:
        this.link.state === "up" && this.scenario !== "empty"
          ? "Port 51413 is reserved by Windows or in use; using 50122 until the next restart"
          : null,
      settings: { ...this.settings },
      sample: {
        at_unix: this.hist.end_unix,
        up: this.hist.up[last] ?? 0,
        down: this.hist.down[last] ?? 0,
        disk: this.hist.disk[last] ?? 0,
      },
      events_rev: this.eventsRev,
    };
  }

  private emit() {
    const s = this.snap();
    this.subs.forEach((cb) => cb(s));
  }

  private find(h: string): MockTorrent {
    const t = this.torrents.find((t) => t.info_hash === h);
    if (!t) throw new Error("No such torrent");
    return t;
  }

  // ---- Api --------------------------------------------------------------------------------

  async snapshot() {
    return this.snap();
  }
  onSnapshot(cb: (s: Snapshot) => void): Unsubscribe {
    this.subs.add(cb);
    return () => this.subs.delete(cb);
  }
  async history(): Promise<History> {
    return {
      end_unix: this.hist.end_unix,
      up: [...this.hist.up],
      down: [...this.hist.down],
      disk: [...this.hist.disk],
    };
  }
  async window(from: number, to: number): Promise<WindowShare[]> {
    const end = this.hist.end_unix;
    const a = Math.max(0, SPAN - 1 - (end - from));
    const b = Math.min(SPAN - 1, SPAN - 1 - (end - to));
    const out: WindowShare[] = [];
    for (const t of this.torrents) {
      let up = 0;
      let down = 0;
      let peers = 0;
      for (let i = a; i <= b; i++) {
        up += t.hist.up[i] ?? 0;
        down += t.hist.down[i] ?? 0;
        peers = Math.max(peers, t.hist.peers[i] ?? 0);
      }
      if (up + down > 0)
        out.push({ info_hash: t.info_hash, name: t.name, up, down, peers_max: peers });
    }
    return out.sort((x, y) => y.up + y.down - (x.up + x.down));
  }
  async events() {
    return [...this.log];
  }
  async daily() {
    return this.days.map((d) => ({ ...d }));
  }
  async files(h: string): Promise<FileRow[]> {
    const t = this.find(h);
    const share = t.selected_bytes ? t.progress_bytes / t.selected_bytes : 0;
    return t.files.map((f, index) => {
      const included = !t.only || t.only.has(index);
      const have = !included ? 0 : t.finished || t.kind === "air" ? f.length : Math.floor(f.length * Math.min(1, share * (0.6 + (index % 3) * 0.3)));
      return { index, path: f.path, length: f.length, have_bytes: Math.min(have, f.length), included };
    });
  }
  async haves(h: string): Promise<Haves> {
    const t = this.find(h);
    const bits = new Uint8Array(Math.ceil(t.pieces / 8));
    const share = t.kind === "air" || t.finished ? 1 : t.progress_bytes / t.selected_bytes;
    const r = rng(t.pieces);
    for (let i = 0; i < t.pieces; i++) {
      // downloads fill in runs, not uniformly: more at the start, some islands later
      const bias = 1 - i / t.pieces;
      if (r() < share * (0.55 + bias * 0.9)) bits[i >> 3] |= 0x80 >> (i & 7);
    }
    return { bits, pieces: t.pieces };
  }

  async preview(source: Source, airFolder: string | null, _kind: Kind): Promise<Preview> {
    const magnet = "magnet" in source || "url" in source;
    await sleep(magnet ? 1400 : 250);
    // links are always resolved for Intake, which lives on the regular network
    const key = "magnet" in source ? source.magnet : "url" in source ? source.url : source.file;
    let t = this.previews.get(key);
    if (!t) {
      const base = magnet
        ? "Wikipedia — article dump, December 2026"
        : (key.split(/[\\/]/).pop() ?? "torrent").replace(/\.torrent$/i, "");
      const content: ContentHint = /iso|linux|ubuntu|fedora|debian/i.test(base)
        ? "disk"
        : /flac|mp3|музык|audio/i.test(base)
          ? "audio"
          : "video";
      t = makeTorrent(
        {
          name: base,
          kind: "intake",
          size: (magnet ? 22 : 3 + rand() * 18) * GB,
          content,
          amount: 0,
          folder: DL,
          agoDays: 0,
        },
        this.now,
      );
      this.previews.set(key, t);
    }
    const files = t.files.map((f, index) => ({ index, path: f.path, length: f.length }));
    return {
      info_hash: t.info_hash,
      name: t.name,
      total_bytes: t.total_bytes,
      private: false,
      tracker_hosts: t.trackers.map((x) => x.host),
      files,
      already: null,
      air: airFolder
        ? {
            folder: airFolder,
            files_total: files.length,
            files_found: /пуст|empty/i.test(airFolder) ? 0 : files.length,
            missing: /пуст|empty/i.test(airFolder) ? files.map((f) => f.path.join("\\")) : [],
            wrong_size: [],
          }
        : null,
    };
  }

  async add(req: AddRequest): Promise<string> {
    await sleep(200);
    const key =
      "magnet" in req.source ? req.source.magnet : "url" in req.source ? req.source.url : req.source.file;
    const p = this.previews.get(key);
    if (!p) throw new Error("Preview the torrent first");
    this.previews.delete(key);
    const t: MockTorrent = { ...p, kind: req.kind, hist: { up: [], down: [], peers: [] } };
    t.hist.up = this.hist.up.map(() => 0);
    t.hist.down = this.hist.down.map(() => 0);
    t.hist.peers = this.hist.up.map(() => 0);
    t.only = req.only_files ? new Set(req.only_files) : null;
    t.selected_bytes = t.only
      ? t.files.reduce((a, f, i) => (t.only!.has(i) ? a + f.length : a), 0)
      : t.total_bytes;
    t.added_unix = this.now;
    if (req.kind === "air") {
      t.folder = req.folder;
      t.state = "checking";
      t.check_fraction = 0;
      t.progress_bytes = 0;
      t.ratio_limit = null;
      t.queue_pos = null;
    } else {
      t.folder = `${req.folder}\\${t.name}`;
      t.state = req.start_paused ? "paused" : "queued";
      t.pause_reason = req.start_paused ? "manual" : "queue";
      t.ratio_limit = req.ratio_limit;
      t.queue_pos = Math.max(-1, ...this.torrents.map((x) => x.queue_pos ?? -1)) + 1;
    }
    this.torrents.push(t);
    this.event("added", "Torrent added", t);
    this.emit();
    return t.info_hash;
  }

  async setPaused(h: string, paused: boolean) {
    const t = this.find(h);
    if (paused) {
      t.state = "paused";
      t.pause_reason = "manual";
    } else if (t.kind === "intake" && !t.finished) {
      t.state = "queued";
      t.pause_reason = "queue";
    } else {
      if (t.state === "done") t.ratio_limit = null;
      t.state = "seeding";
      t.pause_reason = null;
      if (!t.upBase) t.upBase = 0.2 * MB;
    }
    this.emit();
  }
  async recheck(h: string) {
    const t = this.find(h);
    t.state = "checking";
    t.check_fraction = 0;
    t.error = null;
    this.emit();
  }
  async remove(h: string, deleteFiles: boolean) {
    const t = this.find(h);
    if (deleteFiles && t.kind === "air") throw new Error("Files of Air torrents are never deleted");
    this.torrents = this.torrents.filter((x) => x !== t);
    this.event("removed", "Torrent removed", t);
    this.emit();
  }
  async setFiles(h: string, files: number[]) {
    const t = this.find(h);
    t.only = new Set(files);
    t.selected_bytes = t.files.reduce((a, f, i) => (t.only!.has(i) ? a + f.length : a), 0);
    t.progress_bytes = Math.min(t.progress_bytes, t.selected_bytes);
    this.emit();
  }
  async moveInQueue(h: string, pos: number) {
    const q = this.torrents
      .filter((t) => t.kind === "intake" && !t.finished)
      .sort((a, b) => (a.queue_pos ?? 0) - (b.queue_pos ?? 0));
    const t = this.find(h);
    const rest = q.filter((x) => x !== t);
    rest.splice(Math.max(0, Math.min(pos, rest.length)), 0, t);
    rest.forEach((x, i) => (x.queue_pos = i));
    this.tick();
  }
  async setRatio(h: string, r: number | null) {
    this.find(h).ratio_limit = r;
    this.emit();
  }
  async setSpeedMode(m: SpeedMode) {
    this.settings.speed_mode = m;
    this.emit();
  }
  async setMaxActive(n: number) {
    this.settings.max_active_downloads = Math.max(1, Math.min(10, n));
    this.emit();
  }
  async setDefaultRatio(r: number | null) {
    this.settings.default_ratio_limit = r;
    this.emit();
  }
  async appSettings() {
    return { ...this.app };
  }
  async setAppSettings(s: AppSettings) {
    this.app = { ...s };
  }
  async freeSpace(path: string) {
    return /^c:/i.test(path) ? 38 * GB : 412 * GB;
  }
  async pickTorrent() {
    return "C:\\Users\\you\\Downloads\\Fedora-Workstation-Live-x86_64-43.torrent";
  }
  async pickFolder(start: string | null) {
    return start ?? DL;
  }
  async reveal(_path: string) {}
  onDrop(_cb: (paths: string[]) => void): Unsubscribe {
    return () => {};
  }
  onOpen(_cb: (items: string[]) => void): Unsubscribe {
    return () => {};
  }
  onAfterDone(_cb: (e: { action: AppSettings["after_done"]; seconds: number }) => void): Unsubscribe {
    return () => {};
  }
  async cancelAfterDone() {}
  windowMinimize() {}
  windowToggleMaximize() {}
  windowClose() {}
  onMaximizedChange(_cb: (m: boolean) => void): Unsubscribe {
    return () => {};
  }

  private addLog(line: Omit<LogLine, "at_ms">) {
    const l = { ...line, at_ms: Date.now() };
    this.logLines.push(l);
    if (this.logLines.length > 2000) this.logLines.shift();
    this.logSubs.forEach((cb) => cb([l]));
  }

  async peers(h: string): Promise<PeerDetail[]> {
    const t = this.find(h);
    const r = rng(parseInt(t.info_hash.slice(0, 6), 16));
    const clients = ["qBittorrent 5.0.3", "Transmission 4.0.6", "µTorrent 3.6.0", "libtorrent 2.0.10", "Deluge 2.1.1", "rqbit 9.1.0", null];
    const live = t.peers_connected;
    const total = live + Math.floor(r() * 6) + (live ? 2 : 0);
    const out: PeerDetail[] = [];
    for (let i = 0; i < total; i++) {
      const state = i < live ? "live" : (["connecting", "queued", "dead", "not_needed"] as const)[Math.floor(r() * 4)];
      const isLive = state === "live";
      const share = live ? 1 / live : 0;
      out.push({
        addr: `${[185, 94, 46, 79, 213, 2][i % 6]}.${Math.floor(r() * 255)}.${Math.floor(r() * 255)}.${Math.floor(r() * 254) + 1}:${10000 + Math.floor(r() * 50000)}`,
        client: isLive ? clients[Math.floor(r() * clients.length)] : null,
        conn_kind: isLive ? (r() < 0.75 ? "tcp" : "utp") : null,
        state,
        progress: isLive ? Math.round(r() * 100) / 100 : null,
        downloaded_bytes: isLive && t.kind === "intake" ? Math.floor(r() * 400 * MB) : 0,
        uploaded_bytes: isLive ? Math.floor(r() * 900 * MB) : 0,
        down_bps: isLive ? Math.floor(t.down_bps * share * (0.6 + r() * 0.8)) : 0,
        up_bps: isLive ? Math.floor(t.up_bps * share * (0.6 + r() * 0.8)) : 0,
      });
    }
    return out;
  }
  async sessionStats(): Promise<SessionStats> {
    const live = this.torrents.reduce((a, t) => a + (this.live(t) ? t.peers_connected : 0), 0);
    return {
      uptime_secs: this.now - this.started + 7700,
      downloaded_bytes: this.sessDown,
      uploaded_bytes: this.sessUp,
      peers_live: live,
      peers_connecting: 4,
      peers_queued: 11,
      peers_seen: live + 63,
      peers_dead: 27,
      peers_not_needed: 5,
      tcp: { attempts: 412, successes: 158, errors: 211 },
      utp: this.settings.utp || this.settings.intake_utp ? { attempts: 96, successes: 41, errors: 38 } : { attempts: 0, successes: 0, errors: 0 },
      blocked_incoming: 0,
      blocked_outgoing: 0,
      dht:
        this.settings.dht || this.settings.intake_dht
          ? { nodes: (this.settings.dht ? 140 : 0) + (this.settings.intake_dht ? 312 : 0), outstanding_requests: 4 }
          : null,
    };
  }
  async setLimits(up: number | null, down: number | null) {
    this.settings.upload_limit_kib = up;
    this.settings.download_limit_kib = down;
    this.emit();
  }
  async setNetwork(kind: Kind, net: NetworkSettings) {
    const onOff = (b: boolean) => (b ? "on" : "off");
    if (kind === "air") {
      if (net.lsd || net.upnp) throw new Error("LSD and UPnP are not available on Air: they would bypass the adapter");
      this.settings.dht = net.dht;
      this.settings.utp = net.utp;
      this.addLog({ level: "INFO", target: "bolttorrent_core::engine", text: `Air session restarted: DHT ${onOff(net.dht)}, uTP ${onOff(net.utp)}` });
    } else {
      this.settings.intake_dht = net.dht;
      this.settings.intake_utp = net.utp;
      this.settings.intake_lsd = net.lsd;
      this.settings.intake_upnp = net.upnp;
      this.addLog({
        level: "INFO",
        target: "bolttorrent_core::engine",
        text: `Intake session restarted: DHT ${onOff(net.dht)}, uTP ${onOff(net.utp)}, LSD ${onOff(net.lsd)}, UPnP ${onOff(net.upnp)}`,
      });
    }
    this.emit();
  }
  async addPeers(_h: string, peers: string[]) {
    return peers.filter((p) => /^\[?[0-9a-f.:]+\]?:\d+$/i.test(p.trim())).length;
  }
  async saveTorrent(_h: string, name: string) {
    return `C:\\Users\\you\\Desktop\\${name}.torrent`;
  }
  async saveCachedTorrent(_i: string, name: string) {
    return `C:\\Users\\you\\Desktop\\${name}.torrent`;
  }
  async createTorrent(req: CreateRequest): Promise<Created> {
    const total = 23.4 * GB;
    this.creating = { done: 0, total };
    for (let i = 1; i <= 25; i++) {
      await sleep(100);
      this.creating = { done: (total * i) / 25, total };
    }
    this.creating = null;
    const name = req.name || req.path.split(/[\\/]/).pop() || "release";
    const created: Created = { info_hash: hash(), name, total_bytes: total, piece_length: 8 * MB, pieces: Math.ceil(total / (8 * MB)), file: req.output };
    if (req.seed) {
      const t = makeTorrent({ name, kind: "air", size: total, content: "video", amount: 0, state: "checking", folder: req.path, agoDays: 0, priv: req.private }, this.now);
      t.info_hash = created.info_hash;
      t.check_fraction = 0;
      this.torrents.push(t);
      this.event("added", "Torrent added", t);
      this.emit();
    }
    return created;
  }
  async createProgress(): Promise<[number, number] | null> {
    return this.creating ? [this.creating.done, this.creating.total] : null;
  }
  async pickFile(_start: string | null) {
    return "E:\\Video\\My release 2026";
  }
  async pickSaveTorrent(name: string) {
    return `C:\\Users\\you\\Desktop\\${name}`;
  }
  async streamUrl(_h: string, _i: number) {
    return "";
  }
  async openInPlayer(_h: string, _i: number | null) {}
  async logs() {
    return [...this.logLines];
  }
  onLog(cb: (l: LogLine[]) => void): Unsubscribe {
    this.logSubs.add(cb);
    return () => this.logSubs.delete(cb);
  }

  /** Demo only: drop or bring back the adapter (Ctrl+Shift+L). */
  toggleAdapter() {
    if (this.up()) {
      this.link = { state: "waiting", reason: "TorrentVPN adapter not found" };
      this.lostSince = this.now;
      this.event("adapter_lost", "TorrentVPN adapter disappeared, all traffic stopped");
    } else {
      this.link = { state: "up", adapter: "TorrentVPN", address: "10.8.0.6", listen_port: 51413 };
      this.lostSince = null;
      this.event("adapter_back", "Adapter available again");
    }
    this.emit();
  }
}

function strip(t: MockTorrent): Torrent {
  const { files: _f, only: _o, upBase: _u, downBase: _d, pieces: _p, hist: _h, ...rest } = t;
  return { ...rest, peers: [...t.peers], trackers: t.trackers.map((x) => ({ ...x })) };
}

function push(a: number[], v: number) {
  a.push(v);
  if (a.length > SPAN) a.shift();
}

function ymd(d: Date): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

export function createMock(): MockEngine {
  return new MockEngine();
}
export type { MockEngine };

const LOGS: Omit<LogLine, "at_ms">[] = [
  { level: "DEBUG", target: "librqbit::peer_connection", text: "203.0.113.7:51413: handshake ok, client qBittorrent 5.0.3" },
  { level: "INFO", target: "librqbit::torrent_state", text: "Arch Linux 2026.12.01: piece 412 verified" },
  { level: "DEBUG", target: "tracker_comms", text: "announce tracker.opentrackr.org: event=none, left=0" },
  { level: "WARN", target: "librqbit::peer_connection", text: "198.51.100.3:6881: connection reset by peer" },
  { level: "INFO", target: "bolttorrent_core::engine", text: "queue: a slot is free, starting Fedora Workstation 43 Live" },
];
function pickLog() {
  return LOGS[Math.floor(rand() * LOGS.length)];
}
