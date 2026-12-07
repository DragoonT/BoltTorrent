import { useEffect, useMemo, useRef, useState } from "react";
import type { EngineEvent, Kind } from "../api/types";
import { bytes, clock, count, duration, speed, speedParts } from "../format";
import { L } from "../i18n";
import { eventFor, eventText, eventTone } from "../present";
import { G, Icon } from "./ui";
import { openSettingsAt } from "./Settings";
import { torrentsOf, useStore } from "../store";

const SPAN = 1800;
const H = 262;
const TOP = 136; // the graph starts under the big number and its line
const BASE = H - 26; // baseline, the time axis is under it

interface Bucket {
  x: number;
  v: number;
  d: number;
}

/** Averages the seconds into buckets about 3 px wide, then softens them a little. */
function buckets(vals: number[], disk: number[] | null, w: number): Bucket[] {
  const n = Math.max(40, Math.floor(w / 3));
  const offset = SPAN - vals.length; // seconds before the history begins
  const raw: Bucket[] = [];
  for (let b = 0; b < n; b++) {
    const a = Math.floor((b * SPAN) / n);
    const z = Math.floor(((b + 1) * SPAN) / n);
    let s = 0;
    let sd = 0;
    let k = 0;
    for (let i = a; i < z; i++) {
      const j = i - offset;
      if (j < 0) continue;
      s += vals[j] ?? 0;
      sd += disk ? (disk[j] ?? 0) : 0;
      k += 1;
    }
    if (k === 0) continue;
    raw.push({ x: ((a + z) / 2 / (SPAN - 1)) * w, v: s / k, d: sd / k });
  }
  return raw.map((p, i) => {
    const l = raw[i - 1] ?? p;
    const r = raw[i + 1] ?? p;
    return { x: p.x, v: (l.v + 2 * p.v + r.v) / 4, d: (l.d + 2 * p.d + r.d) / 4 };
  });
}

function pathOf(pts: { x: number; y: number }[]): string {
  return pts.map((p, i) => `${i ? "L" : "M"}${p.x.toFixed(1)},${p.y.toFixed(1)}`).join("");
}

interface Span {
  from: number;
  to: number;
}

function lostSpans(events: EngineEvent[], now: number, up: boolean): Span[] {
  const out: Span[] = [];
  let open: number | null = null;
  for (const e of [...events].sort((a, b) => a.at_unix - b.at_unix)) {
    if (e.kind === "adapter_lost" && open == null) open = e.at_unix;
    if (e.kind === "adapter_back" && open != null) {
      out.push({ from: open, to: e.at_unix });
      open = null;
    }
  }
  if (open != null && !up) out.push({ from: open, to: now });
  return out;
}

const MARKED: Record<Kind, EngineEvent["kind"][]> = {
  air: ["adapter_lost", "port_fallback", "session_error", "first_copy", "tracker_error", "check_done", "torrent_error"],
  intake: ["port_fallback", "session_error", "download_done", "ratio_reached", "torrent_error"],
};

const EVENT_GLYPH: Record<EngineEvent["kind"], string> = {
  adapter_lost: G.warning,
  adapter_back: G.check,
  port_fallback: G.link,
  tracker_error: G.warning,
  check_done: G.refresh,
  download_done: G.download,
  first_copy: G.upload,
  ratio_reached: G.check,
  added: G.add,
  removed: G.delete,
  torrent_error: G.error,
  session_error: G.error,
};

function today(daily: { date: string; up: number; down: number }[]) {
  const d = new Date();
  const key = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  return daily.find((x) => x.date === key) ?? null;
}

function Overlay({ mode }: { mode: Kind }) {
  const snap = useStore((s) => s.snap);
  const daily = useStore((s) => s.daily);
  const events = useStore((s) => s.events);
  const link = snap?.link;
  const intakeNet = snap?.intake_link;
  const reach = snap?.air_reach;
  const unreachable =
    mode === "air" &&
    link?.state === "up" &&
    !!reach?.up_since_unix &&
    reach.incoming === 0 &&
    Date.now() / 1000 - reach.up_since_unix > 600 &&
    torrentsOf(snap, "air").some((t) => t.state === "seeding");
  const value = mode === "air" ? (snap?.sample?.up ?? snap?.up_bps ?? 0) : (snap?.sample?.down ?? snap?.down_bps ?? 0);
  const [num, unit] = value > 0 ? speedParts(value) : ["0", L("B/s", "Б/с")];
  const list = torrentsOf(snap, mode);
  const day = today(daily);

  let sub: React.ReactNode;
  let bad = false;
  if (mode === "intake" && intakeNet?.state !== "up") {
    bad = intakeNet?.state === "error";
    sub = bad
      ? L(`The download session stopped: ${intakeNet?.reason}. BoltTorrent retries by itself.`, `Сессия загрузок остановилась: ${intakeNet?.reason}. BoltTorrent повторит сам.`)
      : L("Starting the download session…", "Запускаем сессию загрузок…");
  } else if (mode === "air" && (!link || link.state === "starting")) sub = L("Checking the adapter…", "Проверяем адаптер…");
  else if (mode === "air" && link?.state === "waiting") {
    bad = true;
    const lost = events.find((e) => e.kind === "adapter_lost");
    const ago = lost ? duration(Date.now() / 1000 - lost.at_unix) : null;
    sub = L(
      `No adapter, so Air is stopped${ago ? ` (${ago} ago)` : ""}. It picks up again when the adapter is back; downloads keep going.`,
      `Адаптера нет — Эфир остановлен${ago ? ` ${ago} назад` : ""}. Начнём сами, когда адаптер вернётся; загрузки идут.`,
    );
  } else if (mode === "air") {
    const giving = list.filter((t) => t.up_bps > 0).length;
    const peers = list.reduce((a, t) => a + t.peers_connected, 0);
    sub = [
      day ? L(`${bytes(day.up)} sent today`, `сегодня отдано ${bytes(day.up)}`) : null,
      list.length ? L(`${giving} of ${list.length} sending`, `отдают ${giving} из ${list.length}`) : L("nothing seeding yet", "раздач пока нет"),
      peers ? count(peers, ["peer", "peers"], ["пир", "пира", "пиров"]) : null,
    ]
      .filter(Boolean)
      .join(" · ");
  } else {
    const dl = list.filter((t) => t.state === "downloading");
    const queued = list.filter((t) => t.state === "queued").length;
    const left = dl.reduce((a, t) => a + (t.selected_bytes - t.progress_bytes), 0);
    const rate = dl.reduce((a, t) => a + t.down_bps, 0);
    sub = [
      dl.length ? L(`${dl.length} downloading`, `качается ${dl.length}`) : L("nothing downloading now", "сейчас ничего не качается"),
      queued ? L(`${queued} queued`, `в очереди ${queued}`) : null,
      rate > 0 && left > 0 ? L(`all done in ~${duration(left / rate)}`, `всё будет через ~${duration(left / rate)}`) : null,
      day ? L(`${bytes(day.down)} received today`, `сегодня пришло ${bytes(day.down)}`) : null,
    ]
      .filter(Boolean)
      .join(" · ");
  }

  return (
    <div className="ov">
      <div className="ov-l">{mode === "air" ? L("AIR · UPLOAD", "ЭФИР · ОТДАЧА") : L("INTAKE · DOWNLOAD", "ПРИЁМНАЯ · ПРИЁМ")}</div>
      <div className={`ov-big${value > 0 ? "" : " ov-zero"}`} aria-live="off">
        {num}
        <span className="ov-unit">{unit}</span>
      </div>
      <div className={`ov-sub${bad ? " ov-bad" : ""}`}>{sub}</div>
      {unreachable && (
        <div className="ov-warn" role="status">
          {L(
            "No peer has connected in since Air started: peers can't reach this adapter, so seeding barely happens. ",
            "С запуска Эфира к вам не подключился ни один пир: до этого адаптера не достучаться, и раздача почти не идёт. ",
          )}
          <button type="button" className="linkbtn" onClick={() => openSettingsAt("network")}>
            {L("Why and what to do", "Почему и что делать")}
          </button>
        </div>
      )}
    </div>
  );
}

export function Hero() {
  const mode = useStore((s) => s.mode);
  const history = useStore((s) => s.history);
  const snap = useStore((s) => s.snap);
  const events = useStore((s) => s.events);
  const brush = useStore((s) => s.brush);
  const shares = useStore((s) => s.shares);
  const setBrush = useStore((s) => s.setBrush);
  const ref = useRef<HTMLDivElement>(null);
  const [w, setW] = useState(1180);
  const [drag, setDrag] = useState<{ x0: number; x1: number } | null>(null);
  const [hover, setHover] = useState<number | null>(null);
  // keyboard: a cursor in seconds back from the end, and the anchor of a Shift selection
  const [cursor, setCursor] = useState<number | null>(null);
  const [anchor, setAnchor] = useState<number | null>(null);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setW(el.clientWidth));
    ro.observe(el);
    setW(el.clientWidth);
    return () => ro.disconnect();
  }, []);

  const end = history?.end_unix ?? Math.floor(Date.now() / 1000);
  const start = end - SPAN + 1;
  const xOf = (t: number) => ((t - start) / (SPAN - 1)) * w;
  const tOf = (x: number) => Math.round(start + (Math.max(0, Math.min(w, x)) / w) * (SPAN - 1));

  const series = history ? (mode === "air" ? history.up : history.down) : [];
  const disk = history && mode === "intake" ? history.disk : null;
  const pts = useMemo(() => buckets(series, disk, w), [series, disk, w]);
  const top = Math.max(0, ...pts.map((p) => Math.max(p.v, p.d)));
  const hasData = top > 0;
  const peak = Math.max(64 * 1024, top);
  const yOf = (v: number) => BASE - (v / (peak * 1.08)) * (BASE - TOP);
  const line = pts.map((p) => ({ x: p.x, y: yOf(p.v) }));
  const area = line.length
    ? `${pathOf(line)}L${line[line.length - 1].x.toFixed(1)},${BASE}L${line[0].x.toFixed(1)},${BASE}Z`
    : "";
  const diskLine = disk ? pathOf(pts.map((p) => ({ x: p.x, y: yOf(p.d) }))) : "";
  const last = line[line.length - 1];

  const kindOf = (h: string) => snap?.torrents.find((t) => t.info_hash === h)?.kind ?? null;
  const marks = events.filter(
    (e) => e.at_unix >= start && MARKED[mode].includes(e.kind) && eventFor(e, mode, kindOf),
  );
  const spans = mode === "air" ? lostSpans(events, end, snap?.link.state === "up") : [];
  // only the latest loss is labelled: two labels side by side would run into each other
  const labelled = new Set(marks.filter((e) => e.kind === "adapter_lost").slice(0, 1));

  // the time axis: every 5 minutes on the clock, "now" at the right edge
  const ticks: number[] = [];
  for (let t = Math.ceil(start / 300) * 300; t < end - 150; t += 300) ticks.push(t);

  const band = drag
    ? { a: Math.min(drag.x0, drag.x1), b: Math.max(drag.x0, drag.x1) }
    : brush
      ? { a: xOf(brush.from), b: xOf(brush.to) }
      : null;

  const local = (e: React.PointerEvent) => e.clientX - (ref.current?.getBoundingClientRect().left ?? 0);

  let bubble: React.ReactNode = null;
  if (brush && band && history && !drag) {
    const a = Math.max(0, brush.from - start - (SPAN - series.length));
    const b = Math.max(0, brush.to - start - (SPAN - series.length));
    let sum = 0;
    let sumDisk = 0;
    for (let i = a; i <= b && i < series.length; i++) {
      sum += series[i] ?? 0;
      sumDisk += disk?.[i] ?? 0;
    }
    const mine = (shares ?? []).filter((s) => kindOf(s.info_hash) === mode && (mode === "air" ? s.up : s.down) > 0);
    const top = mine[0];
    const right = band.b > w * 0.68;
    bubble = (
      <div
        className={`bubble${right ? " bubble-l" : ""}`}
        style={right ? { right: w - band.a + 10 } : { left: band.b + 10 }}
      >
        <div>
          <b>
            {clock(brush.from)}–{clock(brush.to)}
          </b>
          {mode === "air" ? (
            <>
              {" "}
              · {L("sent", "ушло")} <b>{bytes(sum)}</b>
            </>
          ) : (
            <>
              {" "}
              · {L("received", "пришло")} <b>{bytes(sum)}</b> · {L("to disk", "на диск")} {bytes(sumDisk)}
            </>
          )}
        </div>
        <div className="bubble-2">
          {shares == null
            ? L("working out who…", "считаем, кто…")
            : top
              ? `${mine.length > 1 ? L("most: ", "больше всех — ") : ""}${top.name}: ${bytes(mode === "air" ? top.up : top.down)}${
                  mode === "air" && top.peers_max
                    ? L(`, up to ${count(top.peers_max, ["peer", "peers"], ["пира", "пиров", "пиров"])}`, `, до ${count(top.peers_max, ["peer", "peers"], ["пира", "пиров", "пиров"])}`)
                    : ""
                }`
              : L("nothing moved in this time", "в это время ничего не передавалось")}
        </div>
        {mine.length > 1 && <div className="bubble-3">
            {L(
              `and ${count(mine.length - 1, ["more", "more"], ["раздача", "раздачи", "раздач"])}, highlighted in the list`,
              `и ещё ${count(mine.length - 1, ["more", "more"], ["раздача", "раздачи", "раздач"])} — подсвечены в списке`,
            )}
          </div>}
      </div>
    );
  }

  const cursorX = cursor != null ? xOf(end - cursor) : null;
  const pointer = hover ?? cursorX;
  let tip: React.ReactNode = null;
  if (pointer != null && !drag && history) {
    const hover = pointer;
    const t = tOf(hover);
    const i = t - start - (SPAN - series.length);
    const v = series[i] ?? 0;
    tip = (
      <>
        <div className="xhair" style={{ left: hover }} />
        <div className="xtip" style={hover > w - 160 ? { right: w - hover + 8 } : { left: hover + 8 }}>
          {clock(t, true)} · {speed(v)}
        </div>
      </>
    );
  }

  return (
    <div
      className={`hero hero-${mode}`}
      ref={ref}
      style={{ height: H }}
      onPointerDown={(e) => {
        if (e.button !== 0) return;
        (e.target as Element).setPointerCapture?.(e.pointerId);
        const x = local(e);
        setDrag({ x0: x, x1: x });
      }}
      onPointerMove={(e) => {
        const x = local(e);
        if (drag) setDrag({ ...drag, x1: x });
        else setHover(x);
      }}
      onPointerLeave={() => setHover(null)}
      tabIndex={0}
      onFocus={() => cursor == null && setCursor(0)}
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget as Node)) {
          setCursor(null);
          setAnchor(null);
        }
      }}
      onKeyDown={(e) => {
        if (e.target !== e.currentTarget) return;
        const step = e.key === "PageUp" || e.key === "PageDown" ? 300 : 60;
        let next: number | null = null;
        const cur = cursor ?? 0;
        if (e.key === "ArrowLeft" || e.key === "PageUp") next = Math.min(SPAN - 1, cur + step);
        else if (e.key === "ArrowRight" || e.key === "PageDown") next = Math.max(0, cur - step);
        else if (e.key === "Home") next = SPAN - 1;
        else if (e.key === "End") next = 0;
        else if (e.key === "Escape" && (brush || anchor != null)) {
          e.stopPropagation();
          setAnchor(null);
          setBrush(null);
          return;
        } else return;
        e.preventDefault();
        if (e.shiftKey) {
          const a = anchor ?? cur;
          setAnchor(a);
          const from = end - Math.max(a, next);
          const to = end - Math.min(a, next);
          if (to - from >= 30) setBrush({ from, to });
        } else setAnchor(null);
        setCursor(next);
      }}
      onPointerUp={(e) => {
        if (!drag) return;
        const x = local(e);
        const a = Math.min(drag.x0, x);
        const b = Math.max(drag.x0, x);
        setDrag(null);
        if (b - a < 6) setBrush(null);
        else setBrush({ from: tOf(a), to: tOf(b) });
      }}
      role="group"
      aria-roledescription={L("graph", "график")}
      aria-label={L(
        `${mode === "air" ? "Upload" : "Download"} over the last 30 minutes. Arrow keys move in time, Shift with arrows selects a span, Esc clears it`,
        `${mode === "air" ? "Отдача" : "Приём"} за последние 30 минут. Стрелки — время, Shift со стрелками — выделить промежуток, Esc — снять выделение`,
      )}
    >
      <svg width={w} height={H} className="hero-svg">
        <defs>
          <linearGradient id={`fill-${mode}`} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor="var(--k)" stopOpacity="0.42" />
            <stop offset="1" stopColor="var(--k)" stopOpacity="0.02" />
          </linearGradient>
          <pattern id="hatch" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
            <rect width="6" height="6" fill="var(--red)" fillOpacity="0.08" />
            <line x1="0" y1="0" x2="0" y2="6" stroke="var(--red)" strokeOpacity="0.35" strokeWidth="1.5" />
          </pattern>
        </defs>
        {spans.map((s, i) => {
          const a = Math.max(0, xOf(s.from));
          const b = Math.min(w, xOf(s.to));
          return b > a ? <rect key={i} x={a} y={TOP - 8} width={Math.max(2, b - a)} height={BASE - TOP + 8} fill="url(#hatch)" /> : null;
        })}
        {hasData && <line x1={0} x2={w} y1={yOf(peak)} y2={yOf(peak)} className="peak-l" />}
        <path d={area} fill={`url(#fill-${mode})`} />
        <path d={pathOf(line)} className="hero-line" />
        {diskLine && <path d={diskLine} className="hero-disk" />}
        <line x1={0} x2={w} y1={BASE} y2={BASE} className="base-l" />
        {last && last.y < BASE - 0.5 && (
          <g>
            <circle cx={last.x} cy={last.y} r={7} className="now-halo" />
            <circle cx={last.x} cy={last.y} r={3.5} className="now-dot" />
          </g>
        )}
      </svg>
      {hasData && (
        <div className="peak-t" style={{ top: yOf(peak) - 18 }}>
          {L("peak", "пик")} {speed(peak)}
        </div>
      )}
      <div className="legend">
        <span>
          <i className="lg-k" />
          {mode === "air" ? L("upload", "отдача") : L("download", "приём")}
        </span>
        {mode === "intake" && (
          <span>
            <i className="lg-disk" />
            {L("to disk", "на диск")}
          </span>
        )}
        {spans.length > 0 && (
          <span>
            <i className="lg-lost" />
            {L("no adapter", "адаптера не было")}
          </span>
        )}
        <span className="lg-span">{L("30 min", "30 мин")}</span>
      </div>
      <Overlay mode={mode} />
      {band && <div className="band" style={{ left: band.a, width: Math.max(1, band.b - band.a) }} />}
      {bubble}
      {tip}
      {marks.map((e, i) => {
        const label = `${clock(e.at_unix)} · ${e.name ? `${e.name}: ` : ""}${eventText(e)}`;
        return (
          <div
            key={`${e.at_unix}-${i}`}
            className={`ev ev-${eventTone(e)}${labelled.has(e) ? " ev-show" : ""}${xOf(e.at_unix) > w * 0.7 ? " ev-r" : ""}`}
            style={{ left: xOf(e.at_unix) }}
          >
            <button type="button" aria-label={label} onPointerDown={(ev) => ev.stopPropagation()}>
              <Icon g={EVENT_GLYPH[e.kind]} />
            </button>
            <em aria-hidden="true">{label}</em>
          </div>
        );
      })}
      {cursor != null && <div className="hero-keys">{L("← → time · Shift to select · Esc to clear", "← → время · Shift — выделить · Esc — снять")}</div>}
      <div className="axis" aria-hidden="true">
        {ticks.map((t) => (
          <span key={t} style={{ left: xOf(t) }}>
            {clock(t)}
          </span>
        ))}
        <span className="axis-now" style={{ right: 12 }}>
          {L("now", "сейчас")}
        </span>
      </div>
    </div>
  );
}
