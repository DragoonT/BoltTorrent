import { useEffect, useMemo, useRef, useState } from "react";
import type { FileRow, PeerDetail, Torrent } from "../api/types";
import { ago, bytes, count, duration, percent, ratio, speed } from "../format";
import { copies, humanError, line, stateWord, tone } from "../present";
import { act, getApi, useStore } from "../store";
import { FileTree, type TreeFile } from "./FileTree";
import { Pieces } from "./Pieces";
import { ratioLabel } from "./Side";
import { Button, G, IconButton, Segmented } from "./ui";

type Tab = "overview" | "files" | "peers" | "trackers";

function Overview({ t }: { t: Torrent }) {
  const api = getApi();
  const [copied, setCopied] = useState(false);
  const kv: [string, React.ReactNode][] = [
    ["Состояние", <span className={`st-${tone(t)}`}>{stateWord(t)}</span>],
    ["Размер", t.selected_bytes !== t.total_bytes ? `${bytes(t.selected_bytes)} из ${bytes(t.total_bytes)}` : bytes(t.total_bytes)],
  ];
  if (t.kind === "intake" && !t.finished) {
    kv.push(["Скачано", `${bytes(t.progress_bytes)} · ${percent(t.progress_bytes / Math.max(1, t.selected_bytes))}`]);
    kv.push(["Приём", speed(t.down_bps)]);
    if (t.eta_secs != null && t.down_bps > 0) kv.push(["Осталось", duration(t.eta_secs)]);
  }
  kv.push(["Отдано", `${bytes(t.uploaded_bytes)} · ${ratio(copies(t))}`]);
  kv.push(["Отдача", speed(t.up_bps)]);
  kv.push([
    "Пиры",
    `${t.peers_connected} подключено · ${
      t.seeders != null ? `в рое ${t.seeders} раздают, ${t.leechers ?? 0} качают` : "трекер ещё не сказал, сколько в рое"
    }`,
  ]);
  kv.push(["Добавлено", ago(t.added_unix)]);
  if (t.finished_unix) kv.push(["Скачано", ago(t.finished_unix)]);
  if (t.first_copy_unix) kv.push(["Первая копия", ago(t.first_copy_unix)]);

  return (
    <div className="dt-body">
      {t.error && <div className="dt-err">{t.error}</div>}
      <div className="dt-line">{line(t)}</div>
      <h4>Куски</h4>
      <Pieces hash={t.info_hash} refreshMs={t.state === "downloading" || t.state === "checking" ? 2000 : 15000} />
      <dl className="dt-kv">
        {kv.map(([k, v]) => (
          <div key={k}>
            <dt>{k}</dt>
            <dd>{v}</dd>
          </div>
        ))}
      </dl>
      {t.kind === "intake" && (
        <div className="dt-ratio">
          <span>Раздавать после загрузки до</span>
          <Segmented
            label="Предел раздачи"
            value={t.ratio_limit == null ? "none" : String(t.ratio_limit)}
            onChange={(v) => act("Не удалось сменить предел раздачи", () => api.setRatio(t.info_hash, v === "none" ? null : Number(v)))}
            options={[
              { value: "1", label: "1×" },
              { value: "2", label: "2×" },
              { value: "3", label: "3×" },
              { value: "none", label: "∞", title: "без предела" },
            ]}
          />
        </div>
      )}
      <div className="dt-path">
        <span title={t.folder}>{t.folder}</span>
        <IconButton g={G.folder} label="Открыть папку" onClick={() => act("Не удалось открыть папку", () => api.reveal(t.folder))} />
      </div>
      <div className="dt-hash">
        <code>{t.info_hash}</code>
        <IconButton
          g={copied ? G.check : G.copy}
          label="Скопировать хеш"
          onClick={() => {
            navigator.clipboard.writeText(t.info_hash).then(() => {
              setCopied(true);
              setTimeout(() => setCopied(false), 1500);
            });
          }}
        />
      </div>
      {t.kind === "intake" && t.finished && t.ratio_limit != null && (
        <p className="cs">Предел {ratioLabel(t.ratio_limit)}: когда отдадим столько, раздача остановится сама.</p>
      )}
    </div>
  );
}

const MEDIA = /\.(mkv|mp4|m4v|webm|avi|mov|ts|m2ts|mp3|flac|m4a|ogg|opus|wav|aac)$/i;

function Files({ t }: { t: Torrent }) {
  const api = getApi();
  const play = useStore((s) => s.play);
  const [rows, setRows] = useState<FileRow[] | null>(null);
  const [sel, setSel] = useState<Set<number> | null>(null);
  const [dirty, setDirty] = useState(false);
  useEffect(() => {
    let stop = false;
    const load = () =>
      api.files(t.info_hash).then(
        (r) => {
          if (stop) return;
          setRows(r);
          setSel((cur) => (dirty && cur ? cur : new Set(r.filter((f) => f.included).map((f) => f.index))));
        },
        () => {},
      );
    load();
    const id = setInterval(load, 3000);
    return () => {
      stop = true;
      clearInterval(id);
    };
  }, [t.info_hash, dirty]); // eslint-disable-line react-hooks/exhaustive-deps
  const files: TreeFile[] = useMemo(
    () => (rows ?? []).map((f) => ({ index: f.index, path: f.path, length: f.length, have: f.have_bytes })),
    [rows],
  );
  if (!rows || !sel) return <div className="dt-body cs">Загружаем список файлов…</div>;
  const editable = t.kind === "intake";
  const size = rows.filter((f) => sel.has(f.index)).reduce((a, f) => a + f.length, 0);
  return (
    <div className="dt-body dt-files">
      <div className="dt-row dt-row-files">
        <p className="cs">
          {editable
            ? "Снимите галочки с ненужного — эти файлы не будут скачиваться. ▶ — смотреть, пока качается."
            : "Эфир раздаёт файлы как есть, ничего не меняя на диске."}
        </p>
        {files.some((f) => MEDIA.test(f.path[f.path.length - 1])) && (
          <Button size="sm" icon={G.open} onClick={() => act("Не удалось открыть плеер", () => api.openInPlayer(t.info_hash, null))}>
            Плейлист в плеере
          </Button>
        )}
      </div>
      <FileTree
        files={files}
        selected={sel}
        editable={editable}
        setSelected={(s) => {
          setSel(s);
          setDirty(true);
        }}
        action={(f) => {
          const name = f.path[f.path.length - 1];
          if (!MEDIA.test(name) || (sel && !sel.has(f.index))) return null;
          return (
            <span className="ft-act">
              <IconButton g={G.play} label={`Смотреть «${name}»`} onClick={() => play({ hash: t.info_hash, index: f.index, name })} />
              <IconButton
                g={G.open}
                label={`Открыть «${name}» в своём плеере`}
                onClick={() => act("Не удалось открыть плеер", () => api.openInPlayer(t.info_hash, f.index))}
              />
            </span>
          );
        }}
      />
      {editable && dirty && (
        <div className="dt-apply">
          <span>
            Выбрано {count(sel.size, "файл", "файла", "файлов")}, {bytes(size)}
          </span>
          <Button variant="ghost" onClick={() => setDirty(false)}>
            Отменить
          </Button>
          <Button
            variant="primary"
            disabled={sel.size === 0}
            onClick={() =>
              act("Не удалось сменить выбор файлов", () => api.setFiles(t.info_hash, [...sel])).then(() => setDirty(false))
            }
          >
            Применить
          </Button>
        </div>
      )}
    </div>
  );
}

type PeerSort = "addr" | "client" | "state" | "progress" | "down" | "up" | "got" | "sent";

const STATE_RU: Record<string, string> = {
  live: "на связи",
  connecting: "подключается",
  queued: "ждёт",
  dead: "отвалился",
  not_needed: "не нужен",
};

/** The full peer table rqbit shows: address, client, TCP/uTP, state, what it has, traffic both ways. */
function Peers({ t }: { t: Torrent }) {
  const api = getApi();
  const askAddPeers = useStore((s) => s.askAddPeers);
  const [rows, setRows] = useState<PeerDetail[] | null>(null);
  const [sort, setSort] = useState<PeerSort>("up");
  const [all, setAll] = useState(false);
  useEffect(() => {
    let stop = false;
    const load = () => api.peers(t.info_hash).then((r) => !stop && setRows(r), () => !stop && setRows([]));
    load();
    const id = setInterval(load, 1500);
    return () => {
      stop = true;
      clearInterval(id);
    };
  }, [t.info_hash]); // eslint-disable-line react-hooks/exhaustive-deps
  if (!rows) return <div className="dt-body cs">Загружаем пиров…</div>;
  const key: Record<PeerSort, (p: PeerDetail) => number | string> = {
    addr: (p) => p.addr,
    client: (p) => p.client ?? "",
    state: (p) => (p.state === "live" ? 0 : 1),
    progress: (p) => -(p.progress ?? -1),
    down: (p) => -p.down_bps,
    up: (p) => -p.up_bps,
    got: (p) => -p.downloaded_bytes,
    sent: (p) => -p.uploaded_bytes,
  };
  const shown = rows
    .filter((p) => all || p.state === "live")
    .sort((x, y) => {
      const a = key[sort](x);
      const b = key[sort](y);
      return typeof a === "number" && typeof b === "number" ? a - b : String(a).localeCompare(String(b));
    });
  const live = rows.filter((p) => p.state === "live").length;
  const th = (k: PeerSort, label: string, r = false) => (
    <th className={r ? "r" : ""} aria-sort={sort === k ? "descending" : undefined} scope="col">
      <button type="button" className={`th${sort === k ? " on" : ""}`} onClick={() => setSort(k)}>
        {label}
      </button>
    </th>
  );
  return (
    <div className="dt-body dt-peers">
      <div className="dt-row">
        <span className="muted">
          на связи {live}, всего известно {rows.length}
        </span>
        <div className="sp" />
        <button type="button" className="linkbtn" onClick={() => setAll(!all)}>
          {all ? "Только на связи" : "Показать всех"}
        </button>
        <Button size="sm" icon={G.people} onClick={() => askAddPeers(t.info_hash)}>
          Добавить пиров…
        </Button>
      </div>
      {shown.length === 0 ? (
        <p className="cs">
          {t.state === "seeding" || t.state === "downloading"
            ? "Пока никто не подключился. Трекер раздаёт наш адрес — пиры придут сами."
            : "Раздача не запущена."}
        </p>
      ) : (
        <div className="tbl-wrap">
          <table className="tbl tbl-peers">
            <thead>
              <tr>
                {th("addr", "Адрес")}
                {th("client", "Клиент")}
                {th("progress", "Есть", true)}
                {th(t.kind === "intake" ? "down" : "up", "Скорость ↓ ↑", true)}
                {th(t.kind === "intake" ? "got" : "sent", "Всего ↓ ↑", true)}
              </tr>
            </thead>
            <tbody>
              {shown.map((p) => (
                <tr key={p.addr} className={p.state === "live" ? "" : "dim"}>
                  <td className="nw">
                    <bdi className="mono">{p.addr}</bdi>
                    <div className="tbl-sub">
                      {p.conn_kind ? p.conn_kind.toUpperCase() : ""} {p.state !== "live" ? STATE_RU[p.state] ?? p.state : ""}
                    </div>
                  </td>
                  <td className="nw" title={p.client ?? undefined}>
                    {p.client ?? <span className="dim">—</span>}
                  </td>
                  <td className="r nw">{p.progress == null ? "—" : percent(p.progress)}</td>
                  <td className="r nw">
                    <div>↓ {p.down_bps ? speed(p.down_bps) : "—"}</div>
                    <div className="tbl-sub">↑ {p.up_bps ? speed(p.up_bps) : "—"}</div>
                  </td>
                  <td className="r nw">
                    <div>↓ {p.downloaded_bytes ? bytes(p.downloaded_bytes) : "—"}</div>
                    <div className="tbl-sub">↑ {p.uploaded_bytes ? bytes(p.uploaded_bytes) : "—"}</div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}

function Trackers({ t }: { t: Torrent }) {
  return (
    <div className="dt-body">
      <table className="tbl">
        <thead>
          <tr>
            <th>Трекер</th>
            <th>Рой</th>
            <th className="r">Следующий раз</th>
          </tr>
        </thead>
        <tbody>
          {t.trackers.map((x) => (
            <tr key={x.host}>
              <td>
                <div className={x.error ? "st-red" : x.contacted ? "" : "dim"}>{x.host}</div>
                <div className="tbl-sub" title={x.error ?? undefined}>
                  {x.error
                    ? humanError(x.error)
                    : x.last_ok_secs != null
                      ? `ответил ${x.last_ok_secs < 60 ? "только что" : duration(x.last_ok_secs) + " назад"}`
                      : x.contacted
                        ? "ждём ответа"
                        : "ещё не спрашивали"}
                </div>
              </td>
              <td className="nw">{x.seeders != null ? `${x.seeders} / ${x.leechers ?? 0}` : "—"}</td>
              <td className="r nw">{x.next_announce_secs != null ? `через ${duration(x.next_announce_secs)}` : "—"}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <p className="cs">Рой: раздают / качают. Ключ из адреса трекера не показываем.</p>
    </div>
  );
}

export function Details() {
  const hash = useStore((s) => s.details);
  const t = useStore((s) => s.snap?.torrents.find((x) => x.info_hash === s.details) ?? null);
  const openDetails = useStore((s) => s.openDetails);
  const askRemove = useStore((s) => s.askRemove);
  const [tab, setTab] = useState<Tab>("overview");
  const api = getApi();
  const toast = useStore((s) => s.toast);
  const panel = useRef<HTMLElement>(null);
  const back = useRef<HTMLElement | null>(null);

  useEffect(() => setTab("overview"), [hash]);
  useEffect(() => {
    if (!hash) return;
    back.current = (document.activeElement as HTMLElement) ?? null;
    panel.current?.focus();
    return () => {
      // closing gives focus back to where it was, or to the list
      const to = back.current && document.contains(back.current) ? back.current : document.querySelector<HTMLElement>(".rows");
      to?.focus();
    };
  }, [hash]);
  useEffect(() => {
    if (hash && !t) openDetails(null);
  }, [hash, t, openDetails]);
  if (!t) return null;
  const paused = t.state === "paused" || t.state === "done";

  return (
    <aside className={`drawer drawer-${t.kind}`} aria-labelledby="dr-title" ref={panel} tabIndex={-1}>
      <header className="dr-h">
        <i className={`dr-bar row-${tone(t)}`} aria-hidden="true" />
        <div className="dr-t">
          <div className="dr-k">{t.kind === "air" ? "ЭФИР" : "ПРИЁМНАЯ"}</div>
          <h2 id="dr-title" title={t.name}>
            {t.name}
          </h2>
        </div>
        <IconButton g={G.close} label="Закрыть (Esc)" onClick={() => openDetails(null)} />
      </header>
      <div className="dr-tools">
        <Button
          icon={paused ? G.play : G.pause}
          onClick={() => act(paused ? "Не удалось продолжить" : "Не удалось поставить на паузу", () => api.setPaused(t.info_hash, !paused))}
        >
          {paused ? "Продолжить" : "Пауза"}
        </Button>
        <Button icon={G.refresh} onClick={() => act("Не удалось начать проверку", () => api.recheck(t.info_hash))}>
          Проверить
        </Button>
        <IconButton
          g={G.save}
          label="Сохранить .torrent…"
          onClick={() =>
            act("Не удалось сохранить .torrent", async () => {
              const path = await api.saveTorrent(t.info_hash, t.name);
              if (path) toast(`Сохранено: ${path}`, "ok");
            })
          }
        />
        <div className="sp" />
        <Button icon={G.delete} variant="quiet" onClick={() => askRemove(t.info_hash)}>
          Убрать…
        </Button>
      </div>
      <div
        className="dr-tabs"
        role="tablist"
        aria-label="Подробности"
        onKeyDown={(e) => {
          if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
          const keys: Tab[] = ["overview", "files", "peers", "trackers"];
          const i = keys.indexOf(tab);
          const n = keys[(i + (e.key === "ArrowRight" ? 1 : keys.length - 1)) % keys.length];
          setTab(n);
          (e.currentTarget.querySelector(`#tab-${n}`) as HTMLElement | null)?.focus();
        }}
      >
        {(
          [
            ["overview", "Обзор"],
            ["files", "Файлы"],
            ["peers", `Пиры${t.peers_connected ? " · " + t.peers_connected : ""}`],
            ["trackers", `Трекеры${t.trackers.some((x) => x.error) ? " · !" : ""}`],
          ] as [Tab, string][]
        ).map(([k, l]) => (
          <button
            key={k}
            id={`tab-${k}`}
            role="tab"
            aria-selected={tab === k}
            aria-controls="dr-panel"
            tabIndex={tab === k ? 0 : -1}
            className={tab === k ? "on" : ""}
            onClick={() => setTab(k)}
          >
            {l}
          </button>
        ))}
      </div>
      <div className="dr-c" id="dr-panel" role="tabpanel" aria-labelledby={`tab-${tab}`}>
        {tab === "overview" && <Overview t={t} />}
        {tab === "files" && <Files t={t} />}
        {tab === "peers" && <Peers t={t} />}
        {tab === "trackers" && <Trackers t={t} />}
      </div>
    </aside>
  );
}
