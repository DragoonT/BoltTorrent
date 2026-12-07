import { useEffect, useMemo, useRef, useState } from "react";
import type { FileRow, PeerDetail, Priority, Torrent } from "../api/types";
import { ago, bytes, duration, percent, ratio, speed } from "../format";
import { count, L } from "../i18n";
import { copies, humanError, line, stateWord, tone } from "../present";
import { act, getApi, useStore } from "../store";
import { FileTree, type TreeFile } from "./FileTree";
import { Pieces } from "./Pieces";
import { TorrentInfoBlock, TorrentOptions, TrackerEditor } from "./TorrentOptions";
import { ratioLabel } from "./Side";
import { Button, G, Icon, IconButton, Segmented } from "./ui";

type Tab = "overview" | "files" | "peers" | "trackers" | "options";

function Overview({ t }: { t: Torrent }) {
  const api = getApi();
  const [copied, setCopied] = useState(false);
  const kv: [string, React.ReactNode][] = [
    [L("Status", "Состояние"), <span className={`st-${tone(t)}`}>{stateWord(t)}</span>],
    [
      L("Size", "Размер"),
      t.selected_bytes !== t.total_bytes
        ? L(`${bytes(t.selected_bytes)} of ${bytes(t.total_bytes)}`, `${bytes(t.selected_bytes)} из ${bytes(t.total_bytes)}`)
        : bytes(t.total_bytes),
    ],
  ];
  if (t.kind === "intake" && !t.finished) {
    kv.push([L("Downloaded", "Скачано"), `${bytes(t.progress_bytes)} · ${percent(t.progress_bytes / Math.max(1, t.selected_bytes))}`]);
    kv.push([L("Download speed", "Приём"), speed(t.down_bps)]);
    if (t.eta_secs != null && t.down_bps > 0) kv.push([L("Time left", "Осталось"), duration(t.eta_secs)]);
  }
  kv.push([L("Uploaded", "Отдано"), `${bytes(t.uploaded_bytes)} · ${ratio(copies(t))}`]);
  kv.push([L("Upload speed", "Отдача"), speed(t.up_bps)]);
  kv.push([
    L("Peers", "Пиры"),
    `${t.peers_connected} ${L("connected", "подключено")} · ${
      t.seeders != null
        ? L(`swarm: ${t.seeders} seeding, ${t.leechers ?? 0} downloading`, `в рое ${t.seeders} раздают, ${t.leechers ?? 0} качают`)
        : L("the tracker hasn't reported the swarm size yet", "трекер ещё не сказал, сколько в рое")
    }`,
  ]);
  kv.push([L("Added", "Добавлено"), ago(t.added_unix)]);
  if (t.finished_unix) kv.push([L("Completed", "Скачано"), ago(t.finished_unix)]);
  if (t.first_copy_unix) kv.push([L("First copy uploaded", "Первая копия"), ago(t.first_copy_unix)]);

  return (
    <div className="dt-body">
      {t.error && <div className="dt-err">{t.error}</div>}
      <div className="dt-line">{line(t)}</div>
      <h4>{L("Pieces", "Куски")}</h4>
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
          <span>{L("After download, seed up to", "Раздавать после загрузки до")}</span>
          <Segmented
            label={L("Ratio limit", "Предел раздачи")}
            value={t.ratio_limit == null ? "none" : String(t.ratio_limit)}
            onChange={(v) =>
              act(L("Couldn't change the ratio limit", "Не удалось сменить предел раздачи"), () =>
                api.setRatio(t.info_hash, v === "none" ? null : Number(v)),
              )
            }
            options={[
              { value: "1", label: "1×" },
              { value: "2", label: "2×" },
              { value: "3", label: "3×" },
              { value: "none", label: "∞", title: L("no limit", "без предела") },
            ]}
          />
        </div>
      )}
      <div className="dt-path">
        <span title={t.folder}>{t.folder}</span>
        <IconButton
          g={G.folder}
          label={L("Open folder", "Открыть папку")}
          onClick={() => act(L("Couldn't open the folder", "Не удалось открыть папку"), () => api.reveal(t.folder))}
        />
      </div>
      <div className="dt-hash">
        <code>{t.info_hash}</code>
        <IconButton
          g={copied ? G.check : G.copy}
          label={L("Copy hash", "Скопировать хеш")}
          onClick={() => {
            navigator.clipboard.writeText(t.info_hash).then(() => {
              setCopied(true);
              setTimeout(() => setCopied(false), 1500);
            });
          }}
        />
      </div>
      <TorrentInfoBlock t={t} />
      {t.kind === "intake" && t.finished && t.ratio_limit != null && (
        <p className="cs">
          {L(
            `Ratio limit ${ratioLabel(t.ratio_limit)}: seeding stops by itself once this much is uploaded.`,
            `Предел ${ratioLabel(t.ratio_limit)}: когда отдадим столько, раздача остановится сама.`,
          )}
        </p>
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
  if (!rows || !sel) return <div className="dt-body cs">{L("Loading the file list…", "Загружаем список файлов…")}</div>;
  const editable = t.kind === "intake";
  const size = rows.filter((f) => sel.has(f.index)).reduce((a, f) => a + f.length, 0);
  return (
    <div className="dt-body dt-files">
      <div className="dt-row dt-row-files">
        <p className="cs">
          {editable
            ? L(
                "Untick what you don't need — those files won't download. High priority files come first. ▶ plays a file while it downloads.",
                "Снимите галочки с ненужного — эти файлы не будут скачиваться. Файлы с высоким приоритетом качаются первыми. ▶ — смотреть, пока качается.",
              )
            : L("Air seeds the files as they are and changes nothing on disk.", "Эфир раздаёт файлы как есть, ничего не меняя на диске.")}
        </p>
        {files.some((f) => MEDIA.test(f.path[f.path.length - 1])) && (
          <Button
            size="sm"
            icon={G.open}
            onClick={() => act(L("Couldn't open the player", "Не удалось открыть плеер"), () => api.openInPlayer(t.info_hash, null))}
          >
            {L("Open playlist in player", "Плейлист в плеере")}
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
          const on = sel.has(f.index);
          const media = MEDIA.test(name) && on;
          const row = rows.find((r) => r.index === f.index);
          const prio =
            editable && on && row ? (
              <select
                className={`ft-prio${row.priority === "high" ? " ft-prio-hi" : ""}`}
                value={row.priority === "high" ? "high" : "normal"}
                aria-label={L(`Priority of “${name}”`, `Приоритет «${name}»`)}
                onClick={(e) => e.stopPropagation()}
                onChange={(e) =>
                  act(L("Couldn't change the priority", "Не удалось сменить приоритет"), () =>
                    api.setFilePriority(t.info_hash, [f.index], e.target.value as Priority),
                  ).then(() => api.files(t.info_hash).then(setRows, () => {}))
                }
              >
                <option value="normal">{L("Normal", "Обычный")}</option>
                <option value="high">{L("High", "Высокий")}</option>
              </select>
            ) : null;
          if (!media && !prio) return null;
          return (
            <span className="ft-act">
              {prio}
              {media && (
                <>
              <IconButton
                g={G.play}
                label={L(`Play “${name}”`, `Смотреть «${name}»`)}
                onClick={() => play({ hash: t.info_hash, index: f.index, name })}
              />
              <IconButton
                g={G.open}
                label={L(`Open “${name}” in your player`, `Открыть «${name}» в своём плеере`)}
                onClick={() => act(L("Couldn't open the player", "Не удалось открыть плеер"), () => api.openInPlayer(t.info_hash, f.index))}
              />
                </>
              )}
            </span>
          );
        }}
      />
      {editable && dirty && (
        <div className="dt-apply">
          <span>
            {L(
              `${count(sel.size, ["file", "files"], ["файл", "файла", "файлов"])} selected, ${bytes(size)}`,
              `Выбрано ${count(sel.size, ["file", "files"], ["файл", "файла", "файлов"])}, ${bytes(size)}`,
            )}
          </span>
          <Button variant="ghost" onClick={() => setDirty(false)}>
            {L("Discard", "Отменить")}
          </Button>
          <Button
            variant="primary"
            disabled={sel.size === 0}
            onClick={() =>
              act(L("Couldn't change the file selection", "Не удалось сменить выбор файлов"), () => api.setFiles(t.info_hash, [...sel])).then(() =>
                setDirty(false),
              )
            }
          >
            {L("Apply", "Применить")}
          </Button>
        </div>
      )}
    </div>
  );
}

type PeerSort = "addr" | "client" | "state" | "progress" | "down" | "up" | "got" | "sent";

const peerStates = (): Record<string, string> => ({
  live: L("connected", "на связи"),
  connecting: L("connecting", "подключается"),
  queued: L("queued", "ждёт"),
  dead: L("dropped", "отвалился"),
  not_needed: L("not needed", "не нужен"),
});

/** The full peer table rqbit shows: address, client, TCP/uTP, state, what it has, traffic both ways. */
function Peers({ t }: { t: Torrent }) {
  const api = getApi();
  const askAddPeers = useStore((s) => s.askAddPeers);
  const toast = useStore((s) => s.toast);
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
  if (!rows) return <div className="dt-body cs">{L("Loading peers…", "Загружаем пиров…")}</div>;
  const states = peerStates();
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
          {L(`${live} connected, ${rows.length} known`, `на связи ${live}, всего известно ${rows.length}`)}
        </span>
        <div className="sp" />
        <button type="button" className="linkbtn" onClick={() => setAll(!all)}>
          {all ? L("Show connected only", "Только на связи") : L("Show all", "Показать всех")}
        </button>
        <Button size="sm" icon={G.people} onClick={() => askAddPeers(t.info_hash)}>
          {L("Add peers…", "Добавить пиров…")}
        </Button>
      </div>
      {shown.length === 0 ? (
        <p className="cs">
          {t.state === "seeding" || t.state === "downloading"
            ? L(
                "No one has connected yet. The tracker is sharing our address — peers will come on their own.",
                "Пока никто не подключился. Трекер раздаёт наш адрес — пиры придут сами.",
              )
            : L("The torrent isn't running.", "Раздача не запущена.")}
        </p>
      ) : (
        <div className="tbl-wrap">
          <table className="tbl tbl-peers">
            <thead>
              <tr>
                {th("addr", L("Address", "Адрес"))}
                {th("client", L("Client", "Клиент"))}
                {th("progress", L("Has", "Есть"), true)}
                {th(t.kind === "intake" ? "down" : "up", L("Speed ↓ ↑", "Скорость ↓ ↑"), true)}
                {th(t.kind === "intake" ? "got" : "sent", L("Total ↓ ↑", "Всего ↓ ↑"), true)}
                <th scope="col">
                  <span className="sr">{L("Actions", "Действия")}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {shown.map((p) => (
                <tr key={p.addr} className={p.state === "live" ? "" : "dim"}>
                  <td className="nw">
                    {p.encrypted && (
                      <span className="peer-enc" title={L("Encrypted connection", "Зашифрованное соединение")}>
                        <Icon g={G.lock} />
                        <span className="sr">{L("encrypted", "зашифровано")}</span>
                      </span>
                    )}
                    <bdi className="mono">{p.addr}</bdi>
                    <div className="tbl-sub">
                      {p.conn_kind ? p.conn_kind.toUpperCase() : ""} {p.state !== "live" ? states[p.state] ?? p.state : ""}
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
                  <td className="r">
                    <IconButton
                      g={G.cancel}
                      label={L(`Ban ${p.addr}`, `Заблокировать ${p.addr}`)}
                      onClick={() =>
                        act(L("Couldn't ban the peer", "Не удалось заблокировать пира"), async () => {
                          await api.banPeer(p.addr);
                          toast(
                            L(`Banned ${p.addr}. Unban it in Settings → Privacy.`, `${p.addr} заблокирован. Снять блокировку — в настройках, «Приватность».`),
                            "ok",
                          );
                        })
                      }
                    />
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
            <th>{L("Tracker", "Трекер")}</th>
            <th>{L("Swarm", "Рой")}</th>
            <th className="r">{L("Next announce", "Следующий раз")}</th>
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
                      ? x.last_ok_secs < 60
                        ? L("replied just now", "ответил только что")
                        : L(`replied ${duration(x.last_ok_secs)} ago`, `ответил ${duration(x.last_ok_secs)} назад`)
                      : x.contacted
                        ? L("waiting for a reply", "ждём ответа")
                        : L("not contacted yet", "ещё не спрашивали")}
                </div>
              </td>
              <td className="nw">{x.seeders != null ? `${x.seeders} / ${x.leechers ?? 0}` : "—"}</td>
              <td className="r nw">
                {x.next_announce_secs != null
                  ? L(`in ${duration(x.next_announce_secs)}`, `через ${duration(x.next_announce_secs)}`)
                  : "—"}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <TrackerEditor t={t} />
      <p className="cs">
        {L(
          "Swarm: seeding / downloading. The key in the tracker address is hidden.",
          "Рой: раздают / качают. Ключ из адреса трекера не показываем.",
        )}
      </p>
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

  useEffect(() => setTab((useStore.getState().detailsTab as Tab | null) ?? "overview"), [hash]);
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
          <div className="dr-k">{t.kind === "air" ? L("AIR", "ЭФИР") : L("INTAKE", "ПРИЁМНАЯ")}</div>
          <h2 id="dr-title" title={t.name}>
            {t.name}
          </h2>
        </div>
        <IconButton g={G.close} label={L("Close (Esc)", "Закрыть (Esc)")} onClick={() => openDetails(null)} />
      </header>
      <div className="dr-tools">
        <Button
          icon={paused ? G.play : G.pause}
          onClick={() =>
            act(paused ? L("Couldn't resume", "Не удалось продолжить") : L("Couldn't pause", "Не удалось поставить на паузу"), () =>
              api.setPaused(t.info_hash, !paused),
            )
          }
        >
          {paused ? L("Resume", "Продолжить") : L("Pause", "Пауза")}
        </Button>
        <Button icon={G.refresh} onClick={() => act(L("Couldn't start the recheck", "Не удалось начать проверку"), () => api.recheck(t.info_hash))}>
          {L("Recheck", "Проверить")}
        </Button>
        <IconButton
          g={G.save}
          label={L("Save .torrent…", "Сохранить .torrent…")}
          onClick={() =>
            act(L("Couldn't save the .torrent", "Не удалось сохранить .torrent"), async () => {
              const path = await api.saveTorrent(t.info_hash, t.name);
              if (path) toast(L(`Saved: ${path}`, `Сохранено: ${path}`), "ok");
            })
          }
        />
        <div className="sp" />
        <Button icon={G.delete} variant="quiet" onClick={() => askRemove(t.info_hash)}>
          {L("Remove…", "Убрать…")}
        </Button>
      </div>
      <div
        className="dr-tabs"
        role="tablist"
        aria-label={L("Details", "Подробности")}
        onKeyDown={(e) => {
          if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
          const keys: Tab[] = ["overview", "files", "peers", "trackers", "options"];
          const i = keys.indexOf(tab);
          const n = keys[(i + (e.key === "ArrowRight" ? 1 : keys.length - 1)) % keys.length];
          setTab(n);
          (e.currentTarget.querySelector(`#tab-${n}`) as HTMLElement | null)?.focus();
        }}
      >
        {(
          [
            ["overview", L("Overview", "Обзор")],
            ["files", L("Files", "Файлы")],
            ["peers", `${L("Peers", "Пиры")}${t.peers_connected ? " · " + t.peers_connected : ""}`],
            ["trackers", `${L("Trackers", "Трекеры")}${t.trackers.some((x) => x.error) ? " · !" : ""}`],
            ["options", L("Options", "Настройки")],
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
        {tab === "options" && <TorrentOptions t={t} />}
      </div>
    </aside>
  );
}
