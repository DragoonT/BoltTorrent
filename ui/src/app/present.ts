// How a torrent reads in the list: its color and its one-line story.

import type { EngineEvent, Kind, Link, Torrent } from "./api/types";
import { bytes, count, duration, percent, ratio } from "./format";

/** green: giving away; blue: busy (checking, downloading); gray: resting; red: needs a look. */
export type Tone = "green" | "blue" | "gray" | "red";

export function tone(t: Torrent): Tone {
  switch (t.state) {
    case "seeding":
      return "green";
    case "checking":
    case "downloading":
      return "blue";
    case "error":
      return "red";
    // waiting for the adapter is not the torrent's fault: the title bar and the graph say it once
    default:
      return "gray";
  }
}

export function stateWord(t: Torrent): string {
  switch (t.state) {
    case "seeding":
      return t.kind === "intake" ? "раздаётся" : "отдаёт";
    case "checking":
      return "проверка";
    case "downloading":
      return "качается";
    case "queued":
      return "в очереди";
    case "paused":
      return "пауза";
    case "done":
      return "готово";
    case "error":
      return "ошибка";
    case "waiting_adapter":
      return "ждёт адаптер";
  }
}

export const copies = (t: Torrent) => (t.selected_bytes > 0 ? t.uploaded_bytes / t.selected_bytes : 0);

function trackerHost(t: Torrent): string | null {
  const ok = t.trackers.find((x) => !x.error && x.contacted) ?? t.trackers[0];
  return ok ? ok.host : null;
}

function peers(t: Torrent): string {
  return t.peers_connected > 0 ? count(t.peers_connected, "пир", "пира", "пиров") : "пиров пока нет";
}

export function line(t: Torrent, queueNo?: number): string {
  const parts: string[] = [];
  switch (t.state) {
    case "error":
      return t.error ?? "ошибка";
    case "checking":
      return `проверка файлов · ${percent(t.check_fraction ?? 0)}`;
    default:
  }
  if (t.kind === "air") {
    parts.push(`отдано ${bytes(t.uploaded_bytes)}`);
    if (t.state === "paused") parts.unshift("пауза");
    else if (t.state !== "waiting_adapter") parts.push(peers(t));
    const host = trackerHost(t);
    if (host) parts.push(host);
    return parts.join(" · ");
  }
  switch (t.state) {
    case "downloading": {
      parts.push(`${bytes(t.progress_bytes)} из ${bytes(t.selected_bytes)}`);
      if (t.eta_secs != null && t.down_bps > 0) parts.push(`ещё ${duration(t.eta_secs)}`);
      parts.push(peers(t));
      break;
    }
    case "queued":
      parts.push(queueNo ? `в очереди, ${queueNo}-я` : "в очереди");
      parts.push(bytes(t.selected_bytes));
      break;
    case "paused":
      parts.push("пауза");
      parts.push(
        t.finished
          ? `скачано, роздано ${ratio(copies(t))}`
          : `${percent(t.progress_bytes / Math.max(1, t.selected_bytes))} из ${bytes(t.selected_bytes)}`,
      );
      break;
    case "seeding":
      parts.push(
        t.ratio_limit != null
          ? `скачано · раздаём до ${ratio(t.ratio_limit)}, сейчас ${ratio(copies(t))}`
          : `скачано · раздаём без предела, ${ratio(copies(t))}`,
      );
      if (t.peers_connected > 0) parts.push(peers(t));
      break;
    case "done":
      parts.push(`готово · роздано ${ratio(copies(t))}, раздача остановлена`);
      break;
    case "waiting_adapter":
      // the chip says what is going on; the line keeps the numbers
      parts.push(
        t.finished
          ? `скачано · роздано ${ratio(copies(t))}`
          : `${bytes(t.progress_bytes)} из ${bytes(t.selected_bytes)}`,
      );
      break;
    default:
  }
  return parts.join(" · ");
}

/**
 * Network errors come from the OS in English; the common ones read better in plain Russian.
 * The original text stays in the tooltip.
 */
export function humanError(text: string): string {
  const host = text.match(/^([^\s·]+) · /)?.[1];
  const say = (s: string) => (host ? `${host}: ${s}` : s);
  if (/actively refused|10061|connection refused/i.test(text)) return say("трекер не принимает соединения");
  if (/timed? ?out|10060/i.test(text)) return say("трекер не ответил вовремя");
  if (/no such host|failed to lookup|dns|name resolution|11001/i.test(text)) return say("не найден адрес трекера");
  if (/certificate|tls|ssl/i.test(text)) return say("ошибка защищённого соединения");
  if (/unreachable|10051|10065/i.test(text)) return say("трекер недоступен через адаптер");
  if (/reset by peer|10054|broken pipe/i.test(text)) return say("трекер оборвал соединение");
  return text;
}

/** Which events belong on the graph and the journal of a tab. */
export function eventFor(e: EngineEvent, kind: Kind, kindOf: (hash: string) => Kind | null): boolean {
  if (!e.info_hash) return true;
  const k = kindOf(e.info_hash);
  return k == null ? e.kind === "removed" || e.kind === "added" : k === kind;
}

export type EventTone = "red" | "gray" | "green" | "blue" | "amber";
export function eventTone(e: EngineEvent): EventTone {
  switch (e.kind) {
    case "adapter_lost":
    case "torrent_error":
      return "red";
    case "tracker_error":
      return "amber";
    case "first_copy":
    case "adapter_back":
    case "check_done":
      return "green";
    case "download_done":
    case "added":
      return "blue";
    default:
      return "gray";
  }
}

export function linkText(link: Link | undefined): { ok: boolean; text: string } {
  if (!link) return { ok: false, text: "запуск…" };
  if (link.state === "up") return { ok: true, text: link.adapter };
  return { ok: false, text: link.reason };
}

/** A pick of the file type icon for a library tile. */
export const contentGlyph: Record<Torrent["content"], string> = {
  video: "",
  audio: "",
  image: "",
  archive: "",
  disk: "",
  book: "",
  app: "",
  other: "",
};
