// How a torrent reads in the list: its color and its one-line story.

import type { EngineEvent, Kind, Link, Torrent } from "./api/types";
import { bytes, count, duration, percent, ratio } from "./format";
import { L } from "./i18n";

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
      return t.kind === "intake" ? L("seeding", "раздаётся") : L("sharing", "отдаёт");
    case "checking":
      return L("checking", "проверка");
    case "downloading":
      return L("downloading", "качается");
    case "queued":
      return L("queued", "в очереди");
    case "paused":
      return L("paused", "пауза");
    case "done":
      return L("done", "готово");
    case "error":
      return L("error", "ошибка");
    case "waiting_adapter":
      return L("waiting for adapter", "ждёт адаптер");
    case "waiting_network":
      return L("waiting for network", "ждёт сеть");
  }
}

export const copies = (t: Torrent) => (t.selected_bytes > 0 ? t.uploaded_bytes / t.selected_bytes : 0);

function trackerHost(t: Torrent): string | null {
  const ok = t.trackers.find((x) => !x.error && x.contacted) ?? t.trackers[0];
  return ok ? ok.host : null;
}

function peers(t: Torrent): string {
  return t.peers_connected > 0
    ? count(t.peers_connected, ["peer", "peers"], ["пир", "пира", "пиров"])
    : L("no peers yet", "пиров пока нет");
}

const ordinal = (n: number) => {
  const s = n % 100 >= 11 && n % 100 <= 13 ? "th" : (["th", "st", "nd", "rd"][n % 10] ?? "th");
  return `${n}${s}`;
};

/** "queued, 2nd in line". */
const queuedText = (n?: number) =>
  n ? L(`queued, ${ordinal(n)} in line`, `в очереди, ${n}-я`) : L("queued", "в очереди");

export function line(t: Torrent, queueNo?: number): string {
  const parts: string[] = [];
  switch (t.state) {
    case "error":
      return t.error ?? L("error", "ошибка");
    case "checking":
      return L(`checking files · ${percent(t.check_fraction ?? 0)}`, `проверка файлов · ${percent(t.check_fraction ?? 0)}`);
    default:
  }
  if (t.kind === "air") {
    parts.push(L(`${bytes(t.uploaded_bytes)} sent`, `отдано ${bytes(t.uploaded_bytes)}`));
    if (t.state === "paused") parts.unshift(L("paused", "пауза"));
    else if (t.state !== "waiting_adapter") parts.push(peers(t));
    const host = trackerHost(t);
    if (host) parts.push(host);
    return parts.join(" · ");
  }
  const of = (a: number, b: number) => L(`${bytes(a)} of ${bytes(b)}`, `${bytes(a)} из ${bytes(b)}`);
  switch (t.state) {
    case "downloading": {
      parts.push(of(t.progress_bytes, t.selected_bytes));
      if (t.eta_secs != null && t.down_bps > 0) parts.push(L(`${duration(t.eta_secs)} left`, `ещё ${duration(t.eta_secs)}`));
      parts.push(peers(t));
      break;
    }
    case "queued":
      parts.push(queuedText(queueNo));
      parts.push(bytes(t.selected_bytes));
      break;
    case "paused":
      parts.push(L("paused", "пауза"));
      parts.push(
        t.finished
          ? L(`downloaded, shared ${ratio(copies(t))}`, `скачано, роздано ${ratio(copies(t))}`)
          : L(
              `${percent(t.progress_bytes / Math.max(1, t.selected_bytes))} of ${bytes(t.selected_bytes)}`,
              `${percent(t.progress_bytes / Math.max(1, t.selected_bytes))} из ${bytes(t.selected_bytes)}`,
            ),
      );
      break;
    case "seeding":
      parts.push(
        t.ratio_limit != null
          ? L(
              `downloaded · seeding to ${ratio(t.ratio_limit)}, now ${ratio(copies(t))}`,
              `скачано · раздаём до ${ratio(t.ratio_limit)}, сейчас ${ratio(copies(t))}`,
            )
          : L(`downloaded · seeding with no limit, ${ratio(copies(t))}`, `скачано · раздаём без предела, ${ratio(copies(t))}`),
      );
      if (t.peers_connected > 0) parts.push(peers(t));
      break;
    case "done":
      parts.push(
        L(`done · shared ${ratio(copies(t))}, seeding stopped`, `готово · роздано ${ratio(copies(t))}, раздача остановлена`),
      );
      break;
    case "waiting_adapter":
    case "waiting_network":
      // the chip says what is going on; the line keeps the numbers
      parts.push(
        t.finished
          ? L(`downloaded · shared ${ratio(copies(t))}`, `скачано · роздано ${ratio(copies(t))}`)
          : of(t.progress_bytes, t.selected_bytes),
      );
      break;
    default:
  }
  return parts.join(" · ");
}

/**
 * Network errors come from the OS in its own wording; the common ones read better in plain words.
 * The original text stays in the tooltip.
 */
export function humanError(text: string): string {
  const host = text.match(/^([^\s·]+) · /)?.[1];
  const say = (s: string) => (host ? `${host}: ${s}` : s);
  if (/actively refused|10061|connection refused/i.test(text))
    return say(L("the tracker refuses connections", "трекер не принимает соединения"));
  if (/timed? ?out|10060/i.test(text)) return say(L("the tracker did not answer in time", "трекер не ответил вовремя"));
  if (/no such host|failed to lookup|dns|name resolution|11001/i.test(text))
    return say(L("the tracker's address was not found", "не найден адрес трекера"));
  if (/certificate|tls|ssl/i.test(text)) return say(L("secure connection failed", "ошибка защищённого соединения"));
  if (/unreachable|10051|10065/i.test(text))
    return say(L("the tracker can't be reached", "трекер недоступен"));
  if (/reset by peer|10054|broken pipe/i.test(text)) return say(L("the tracker dropped the connection", "трекер оборвал соединение"));
  return text;
}

/**
 * What an engine event says. The engine writes English; in Russian the plain events get their
 * own words, and the ones that carry a detail (a tracker's error, a port) keep it.
 */
export function eventText(e: EngineEvent): string {
  const ru: Partial<Record<EngineEvent["kind"], string>> = {
    adapter_back: "Адаптер снова на месте",
    check_done: "Файлы проверены",
    download_done: "Скачано",
    first_copy: "Отдана первая полная копия",
    ratio_reached: "Роздано до предела",
    added: "Добавлено",
    removed: "Убрано",
  };
  const plain = L("", ru[e.kind] ?? "");
  if (plain) return plain;
  if (e.kind === "adapter_lost") return L(e.text, `Адаптер пропал: ${e.text}`);
  if (e.kind === "session_error") return L(e.text, `Сессия не запустилась: ${e.text}`);
  return humanError(e.text);
}

/** Which events belong on the graph and the journal of a tab. */
export function eventFor(e: EngineEvent, kind: Kind, kindOf: (hash: string) => Kind | null): boolean {
  // the adapter is Air's alone, so its comings and goings stay off Intake's graph and journal
  if (!e.info_hash) return e.scope ? e.scope === kind : !e.kind.startsWith("adapter_") || kind === "air";
  const k = kindOf(e.info_hash);
  return k == null ? e.kind === "removed" || e.kind === "added" : k === kind;
}

export type EventTone = "red" | "gray" | "green" | "blue" | "amber";
export function eventTone(e: EngineEvent): EventTone {
  switch (e.kind) {
    case "adapter_lost":
    case "torrent_error":
    case "session_error":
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
  if (!link) return { ok: false, text: L("starting…", "запуск…") };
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
