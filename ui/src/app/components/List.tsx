import { useEffect, useMemo, useRef, useState } from "react";
import type { Kind, Torrent, WindowShare } from "../api/types";
import { bytes, count, duration, percent, ratio, speed, when } from "../format";
import { L, lang } from "../i18n";
import { copies, line, stateWord, tone } from "../present";
import { act, getApi, torrentsOf, useStore, type Filter, type SortKey } from "../store";
import { Menu, type MenuItem } from "./Menu";
import { Button, G, Icon, IconButton, Segmented } from "./ui";

/** Five cells, one per copy given away; the number says how many exactly. */
function Copies({ t }: { t: Torrent }) {
  const c = copies(t);
  return (
    <div className="copies" title={L(`Sent ${bytes(t.uploaded_bytes)}, ${ratio(c)} of the size`, `Отдано ${bytes(t.uploaded_bytes)} — это ${ratio(c)} от размера`)}>
      <div className="copies-cells" aria-hidden="true">
        {[0, 1, 2, 3, 4].map((i) => {
          const fill = Math.max(0, Math.min(1, c - i));
          return (
            <i key={i}>
              <b style={{ width: `${fill * 100}%` }} />
            </i>
          );
        })}
      </div>
      <span className={c > 0 ? "" : "dim"}>{c > 0 ? ratio(c) : "0×"}</span>
    </div>
  );
}

function shareOf(t: Torrent): { share: number; seed: number | null } {
  const share =
    t.state === "checking" ? (t.check_fraction ?? 0) : t.selected_bytes ? t.progress_bytes / t.selected_bytes : 0;
  const seed = t.finished && t.ratio_limit ? Math.min(1, copies(t) / t.ratio_limit) : null;
  return { share, seed };
}

function Progress({ t }: { t: Torrent }) {
  const { share, seed } = shareOf(t);
  return (
    <div className="prog" title={seed != null ? L(`Shared ${ratio(copies(t))} of ${ratio(t.ratio_limit ?? 0)}`, `Роздано ${ratio(copies(t))} из ${ratio(t.ratio_limit ?? 0)}`) : percent(share)}>
      <div className="prog-bar" aria-hidden="true">
        <b className={`pb-${tone(t)}`} style={{ transform: `scaleX(${seed ?? share})` }} />
      </div>
      <span>{seed != null ? ratio(copies(t)) : percent(share)}</span>
    </div>
  );
}

const pausedNow = (t: Torrent) => t.state === "paused" || t.state === "done";

function rowMenu(t: Torrent, kind: Kind): MenuItem[] {
  const api = getApi();
  const st = useStore.getState();
  const paused = pausedNow(t);
  const items: MenuItem[] = [
    {
      label: paused ? (t.state === "done" ? L("Keep seeding, no limit", "Раздавать дальше, без предела") : L("Resume", "Продолжить")) : L("Pause", "Пауза"),
      icon: paused ? G.play : G.pause,
      hint: L("Space", "Пробел"),
      run: () => act(paused ? L("Couldn't resume", "Не удалось продолжить") : L("Couldn't pause", "Не удалось поставить на паузу"), () => api.setPaused(t.info_hash, !paused)),
    },
    { label: L("Details", "Подробнее"), icon: G.info, hint: "Enter", run: () => st.openDetails(t.info_hash) },
    { label: L("Open folder", "Открыть папку"), icon: G.folder, run: () => act(L("Couldn't open the folder", "Не удалось открыть папку"), () => api.reveal(t.folder)) },
    { label: L("Check files", "Проверить файлы"), icon: G.refresh, run: () => act(L("Couldn't start the check", "Не удалось начать проверку"), () => api.recheck(t.info_hash)) },
    {
      label: L("Save .torrent…", "Сохранить .torrent…"),
      icon: G.save,
      run: () =>
        act(L("Couldn't save the .torrent", "Не удалось сохранить .torrent"), async () => {
          const path = await api.saveTorrent(t.info_hash, t.name);
          if (path) st.toast(L(`Saved: ${path}`, `Сохранено: ${path}`), "ok");
        }),
    },
    { label: L("Add peers…", "Добавить пиров…"), icon: G.people, run: () => st.askAddPeers(t.info_hash) },
    { label: L("Options…", "Настройки раздачи…"), icon: G.settings, run: () => st.openDetails(t.info_hash, "options") },
    {
      label: t.forced ? L("Back to the queue", "Вернуть в очередь") : L("Force start", "Запустить вне очереди"),
      icon: G.play,
      run: () => act(L("Couldn't change forced start", "Не удалось изменить запуск вне очереди"), () => api.setForced(t.info_hash, !t.forced)),
    },
    {
      label: L("Copy magnet link", "Скопировать magnet-ссылку"),
      icon: G.link,
      run: () =>
        act(L("Couldn't make the magnet link", "Не удалось получить magnet-ссылку"), async () => {
          await navigator.clipboard.writeText(await api.magnetLink(t.info_hash));
          st.toast(L("Magnet link copied", "Magnet-ссылка скопирована"), "ok");
        }),
    },
  ];
  if (kind === "intake")
    items.push({
      label: L("Move files…", "Перенести файлы…"),
      icon: G.folder,
      run: async () => {
        const to = await act(L("Couldn't open the folder picker", "Не удалось открыть выбор папки"), () => api.pickFolder(null));
        if (to)
          await act(L("Couldn't move the files", "Не удалось перенести файлы"), async () => {
            await api.moveStorage(t.info_hash, to);
            st.toast(L(`Moved to ${to}`, `Перенесено в ${to}`), "ok");
          });
      },
    });
  if (kind === "intake" && !t.finished && t.queue_pos != null) {
    items.push(
      { sep: true },
      {
        label: L("Move up in queue", "Выше в очереди"),
        icon: G.chevronUp,
        hint: "Alt+↑",
        disabled: t.queue_pos === 0,
        run: () => act(L("Couldn't move it in the queue", "Не удалось сдвинуть в очереди"), () => api.moveInQueue(t.info_hash, (t.queue_pos ?? 0) - 1)),
      },
      {
        label: L("Move down in queue", "Ниже в очереди"),
        icon: G.chevronDown,
        hint: "Alt+↓",
        run: () => act(L("Couldn't move it in the queue", "Не удалось сдвинуть в очереди"), () => api.moveInQueue(t.info_hash, (t.queue_pos ?? 0) + 1)),
      },
      { label: L("Move to top of queue", "Первой в очереди"), icon: G.up, run: () => act(L("Couldn't move it in the queue", "Не удалось сдвинуть в очереди"), () => api.moveInQueue(t.info_hash, 0)) },
    );
  }
  items.push(
    { sep: true },
    {
      label: kind === "air" ? L("Remove from Air…", "Убрать из Эфира…") : L("Remove or delete…", "Убрать или удалить…"),
      icon: G.delete,
      hint: "Del",
      danger: true,
      run: () => st.askRemove(t.info_hash),
    },
  );
  return items;
}

type Click = (t: Torrent, e: React.MouseEvent) => void;

function Row({
  t,
  selected,
  picked,
  share,
  queueNo,
  onClick,
  onMenu,
}: {
  t: Torrent;
  selected: boolean;
  picked: boolean;
  share: WindowShare | undefined;
  queueNo: number | undefined;
  onClick: Click;
  onMenu: (t: Torrent, x: number, y: number) => void;
}) {
  const api = getApi();
  const select = useStore((s) => s.select);
  const openDetails = useStore((s) => s.openDetails);
  const mode = useStore((s) => s.mode);
  const brush = useStore((s) => s.brush);
  const tn = tone(t);
  const paused = pausedNow(t);
  const sp = t.kind === "intake" && t.state === "downloading" ? t.down_bps : t.up_bps;
  const hl = brush && share;
  const dim = brush && !share;
  const amount = share ? (mode === "air" ? share.up : share.down) : 0;
  return (
    <div
      className={`row row-${tn}${selected ? " sel" : ""}${picked ? " pk" : ""}${hl ? " hl" : ""}${dim ? " dim" : ""}`}
      role="option"
      aria-selected={selected || picked}
      id={`row-${t.info_hash}`}
      onClick={(e) => onClick(t, e)}
      onDoubleClick={() => openDetails(t.info_hash)}
      onContextMenu={(e) => {
        e.preventDefault();
        select(t.info_hash);
        onMenu(t, e.clientX, e.clientY);
      }}
    >
      <i className="row-bar" aria-hidden="true" />
      {picked && <Icon g={G.check} className="row-pk" />}
      <div className="row-t">
        <div className="row-n">
          <span className="row-name">{t.name}</span>
          {hl && amount > 0 && (
            <span className="hl-note">
              {mode === "air" ? L("sent", "ушло") : L("received", "пришло")} {bytes(amount)}
            </span>
          )}
          {t.state !== "seeding" && t.state !== "downloading" && <span className={`row-st st-${tn}`}>{stateWord(t)}</span>}
          {t.forced && <span className="row-st st-blue">{L("forced", "вне очереди")}</span>}
          {t.category && <span className="row-tag row-cat">{t.category}</span>}
          {t.tags.map((x) => (
            <span key={x} className="row-tag">
              {x}
            </span>
          ))}
        </div>
        <div className="row-l" title={line(t, queueNo)}>
          {line(t, queueNo)}
        </div>
      </div>
      {t.kind === "air" && t.state !== "checking" ? <Copies t={t} /> : <Progress t={t} />}
      <div className={`row-sp${sp > 0 ? "" : " dim"}`}>
        {sp > 0 && <Icon g={t.kind === "intake" && t.state === "downloading" ? G.down : G.up} className="row-sp-i" />}
        {speed(sp)}
      </div>
      {/* out of the Tab order: the list itself answers Space, Enter, Del and the menu key */}
      <div className="row-act">
        <IconButton
          g={paused ? G.play : G.pause}
          label={paused ? L("Resume", "Продолжить") : L("Pause", "Пауза")}
          tabIndex={-1}
          onClick={(e) => {
            e.stopPropagation();
            select(t.info_hash);
            act(paused ? L("Couldn't resume", "Не удалось продолжить") : L("Couldn't pause", "Не удалось поставить на паузу"), () => api.setPaused(t.info_hash, !paused));
          }}
        />
        <IconButton
          g={G.folder}
          label={L("Open folder", "Открыть папку")}
          tabIndex={-1}
          onClick={(e) => {
            e.stopPropagation();
            select(t.info_hash);
            act(L("Couldn't open the folder", "Не удалось открыть папку"), () => api.reveal(t.folder));
          }}
        />
        <IconButton
          g={G.more}
          label={L("More", "Ещё")}
          tabIndex={-1}
          onClick={(e) => {
            e.stopPropagation();
            select(t.info_hash);
            const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
            onMenu(t, r.right - 4, r.bottom + 4);
          }}
        />
      </div>
    </div>
  );
}

type Col = { key: string; label: string; sort?: SortKey; className?: string; cell: (t: Torrent, q?: number) => React.ReactNode };

const columns = (): Record<Kind, Col[]> => ({
  air: [
    { key: "state", label: L("State", "Состояние"), sort: "state", className: "tt-st", cell: (t) => <span className={`st-${tone(t)}`}>{stateWord(t)}</span> },
    { key: "size", label: L("Size", "Размер"), sort: "size", className: "r", cell: (t) => bytes(t.total_bytes) },
    { key: "up", label: L("Sent", "Отдано"), className: "r", cell: (t) => bytes(t.uploaded_bytes) },
    { key: "ratio", label: L("Copies", "Копии"), sort: "ratio", className: "r", cell: (t) => ratio(copies(t)) },
    { key: "speed", label: L("Upload", "Отдача"), sort: "speed", className: "r", cell: (t) => speed(t.up_bps) },
    { key: "peers", label: L("Peers", "Пиры"), className: "r", cell: (t) => (t.peers_connected ? t.peers_connected : "—") },
    { key: "added", label: L("Added", "Добавлено"), sort: "added", className: "r", cell: (t) => when(t.added_unix) },
  ],
  intake: [
    { key: "state", label: L("State", "Состояние"), sort: "state", className: "tt-st", cell: (t, q) => <span className={`st-${tone(t)}`}>{t.state === "queued" && q ? L(`queued #${q}`, `в очереди, ${q}-я`) : stateWord(t)}</span> },
    { key: "size", label: L("Size", "Размер"), sort: "size", className: "r", cell: (t) => bytes(t.selected_bytes) },
    { key: "progress", label: L("Done", "Готово"), sort: "progress", className: "r", cell: (t) => percent(shareOf(t).share) },
    { key: "down", label: L("Download", "Приём"), sort: "speed", className: "r", cell: (t) => speed(t.down_bps) },
    { key: "upspeed", label: L("Upload", "Отдача"), className: "r", cell: (t) => speed(t.up_bps) },
    { key: "eta", label: L("Left", "Осталось"), className: "r", cell: (t) => (t.eta_secs != null && t.down_bps > 0 ? duration(t.eta_secs) : "—") },
    { key: "peers", label: L("Peers", "Пиры"), className: "r", cell: (t) => (t.peers_connected ? t.peers_connected : "—") },
    { key: "ratio", label: L("Shared", "Роздано"), sort: "ratio", className: "r tt-wide", cell: (t) => (t.finished ? `${ratio(copies(t))}${t.ratio_limit != null ? ` / ${ratio(t.ratio_limit)}` : ""}` : "—") },
    { key: "added", label: L("Added", "Добавлено"), sort: "added", className: "r", cell: (t) => when(t.added_unix) },
  ],
});

function Table({
  rows,
  kind,
  selected,
  picked,
  queueNo,
  onClick,
  onMenu,
}: {
  rows: Torrent[];
  kind: Kind;
  selected: string | null;
  picked: Set<string>;
  queueNo: Map<string, number>;
  onClick: Click;
  onMenu: (t: Torrent, x: number, y: number) => void;
}) {
  const sort = useStore((s) => s.sort[s.mode]);
  const setSort = useStore((s) => s.setSort);
  const openDetails = useStore((s) => s.openDetails);
  const select = useStore((s) => s.select);
  const cols = columns()[kind];
  const head = (label: string, key?: SortKey, className?: string) => (
    <th className={className} aria-sort={key && key === sort ? "descending" : undefined} scope="col">
      {key ? (
        <button type="button" className={`th${key === sort ? " on" : ""}`} onClick={() => setSort(key)}>
          {label}
          {key === sort && <Icon g={G.chevronDown} />}
        </button>
      ) : (
        <span className="th">{label}</span>
      )}
    </th>
  );
  return (
    <table className="tt" role="presentation">
      <thead>
        <tr>
          {head(L("Name", "Название"), "name")}
          {cols.map((c) => head(c.label, c.sort, c.className))}
        </tr>
      </thead>
      <tbody>
        {rows.map((t) => (
          <tr
            key={t.info_hash}
            id={`row-${t.info_hash}`}
            role="option"
            aria-selected={t.info_hash === selected || picked.has(t.info_hash)}
            className={`tt-r row-${tone(t)}${t.info_hash === selected ? " sel" : ""}${picked.has(t.info_hash) ? " pk" : ""}`}
            onClick={(e) => onClick(t, e)}
            onDoubleClick={() => openDetails(t.info_hash)}
            onContextMenu={(e) => {
              e.preventDefault();
              select(t.info_hash);
              onMenu(t, e.clientX, e.clientY);
            }}
          >
            <td className="tt-name" title={t.name}>
              <i className="row-bar" aria-hidden="true" />
              {picked.has(t.info_hash) && <Icon g={G.check} className="row-pk" />}
              <span>{t.name}</span>
            </td>
            {cols.map((c) => (
              <td key={c.key} className={c.className}>
                {c.cell(t, queueNo.get(t.info_hash))}
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function Empty({ mode }: { mode: Kind }) {
  const openGate = useStore((s) => s.openGate);
  const openCreate = useStore((s) => s.openCreate);
  return (
    <div className="empty">
      <div className={`empty-i empty-${mode}`} aria-hidden="true">
        <Icon g={mode === "air" ? G.upload : G.download} />
      </div>
      {mode === "air" ? (
        <>
          <h3>{L("Your seeds will show up here", "Здесь будут ваши раздачи")}</h3>
          <p>
            {L(
              "Drop a .torrent on the window and pick the folder with its files. BoltTorrent checks them and starts seeding, only through the adapter, and never writes to them. No .torrent yet? Create one from a folder.",
              "Перетащите .torrent в окно и укажите папку с файлами. BoltTorrent проверит их и начнёт отдавать — только через адаптер, на диск ничего не пишется. Нет .torrent — создайте его из папки.",
            )}
          </p>
          <div className="empty-b">
            <Button variant="tint" icon={G.add} onClick={() => openGate({ kind: "air", source: null })}>
              {L("Seed your files", "Раздать свои файлы")}
            </Button>
            <Button icon={G.create} onClick={() => openCreate(true)}>
              {L("Create .torrent", "Создать .torrent")}
            </Button>
          </div>
        </>
      ) : (
        <>
          <h3>{L("No downloads yet", "Загрузок пока нет")}</h3>
          <p>
            {L(
              "Drop a .torrent on the window or paste a magnet or http link (Ctrl+V). Downloads use your regular internet connection, not the VPN.",
              "Перетащите .torrent в окно или вставьте magnet- или http-ссылку (Ctrl+V). Загрузки идут через обычный интернет, а не через VPN.",
            )}
          </p>
          <Button variant="primary" icon={G.add} onClick={() => openGate({ kind: "intake", source: null })}>
            {L("Add download", "Добавить загрузку")}
          </Button>
        </>
      )}
    </div>
  );
}

const ORDER: Record<Torrent["state"], number> = {
  error: 0,
  waiting_adapter: 1,
  waiting_network: 1,
  checking: 2,
  downloading: 3,
  seeding: 4,
  queued: 5,
  paused: 6,
  done: 7,
};

function sorted(list: Torrent[], kind: Kind, key: SortKey): Torrent[] {
  const by = (f: (t: Torrent) => number) => [...list].sort((a, b) => f(b) - f(a) || a.name.localeCompare(b.name, lang()));
  switch (key) {
    case "name":
      return [...list].sort((a, b) => a.name.localeCompare(b.name, lang(), { numeric: true }));
    case "speed":
      return by((t) => (kind === "intake" ? t.down_bps * 1e3 + t.up_bps : t.up_bps));
    case "size":
      return by((t) => (kind === "intake" ? t.selected_bytes : t.total_bytes));
    case "progress":
      return by((t) => shareOf(t).share);
    case "added":
      return by((t) => t.added_unix);
    case "ratio":
      return by((t) => copies(t));
    default:
  }
  if (kind === "intake")
    return [...list].sort((a, b) => {
      // unfinished in queue order first, then the finished ones, newest first
      if (a.finished !== b.finished) return a.finished ? 1 : -1;
      if (!a.finished) return (a.queue_pos ?? 0) - (b.queue_pos ?? 0);
      return (b.finished_unix ?? 0) - (a.finished_unix ?? 0);
    });
  return [...list].sort((a, b) => ORDER[a.state] - ORDER[b.state] || b.up_bps - a.up_bps || a.name.localeCompare(b.name, lang()));
}

const filters = (): Record<Kind, { key: Filter; label: string; test: (t: Torrent) => boolean }[]> => ({
  air: [
    { key: "all", label: L("All", "Все"), test: () => true },
    { key: "active", label: L("Seeding", "Отдают"), test: (t) => t.state === "seeding" || t.state === "checking" },
    { key: "waiting", label: L("Stopped", "Стоят"), test: (t) => ["paused", "waiting_adapter"].includes(t.state) },
    { key: "attention", label: L("Errors", "Ошибки"), test: (t) => t.state === "error" },
  ],
  intake: [
    { key: "all", label: L("All", "Все"), test: () => true },
    { key: "active", label: L("Downloading", "Качаются"), test: (t) => !t.finished && (t.state === "downloading" || t.state === "checking") },
    { key: "waiting", label: L("Waiting", "Ждут"), test: (t) => !t.finished && ["queued", "paused", "waiting_network"].includes(t.state) },
    { key: "done", label: L("Done", "Готово"), test: (t) => t.finished },
    { key: "attention", label: L("Errors", "Ошибки"), test: (t) => t.state === "error" },
  ],
});

const sorts = (): { key: SortKey; label: string }[] => [
  { key: "state", label: L("By state", "по состоянию") },
  { key: "name", label: L("By name", "по названию") },
  { key: "speed", label: L("By speed", "по скорости") },
  { key: "size", label: L("By size", "по размеру") },
  { key: "progress", label: L("By progress", "по готовности") },
  { key: "ratio", label: L("By amount shared", "по отданному") },
  { key: "added", label: L("By date added", "по дате добавления") },
];

function Bulk({ hashes, all }: { hashes: string[]; all: Torrent[] }) {
  const api = getApi();
  const setPicked = useStore((s) => s.setPicked);
  const askRemove = useStore((s) => s.askRemove);
  const toast = useStore((s) => s.toast);
  const list = all.filter((t) => hashes.includes(t.info_hash));
  const run = async (what: string, f: (t: Torrent) => Promise<void>) => {
    let failed = 0;
    for (const t of list) {
      try {
        await f(t);
      } catch {
        failed += 1;
      }
    }
    const n = count(failed, ["torrent", "torrents"], ["раздачи", "раздач", "раздач"]);
    if (failed) toast(
        L(
          `${what}: failed for ${n}. Open their details to see why.`,
          `${what}: не получилось для ${n}. Откройте их подробности, там причина.`,
        ),
        "error",
      );
  };
  return (
    <div className="bulk" role="toolbar" aria-label={L("Actions on selected", "Действия с выбранными")}>
      <b>{L(`${list.length} selected`, `Выбрано ${list.length}`)}</b>
      <span className="muted">{bytes(list.reduce((a, t) => a + t.selected_bytes, 0))}</span>
      <div className="sp" />
      <Button size="sm" icon={G.pause} onClick={() => run(L("Pause", "Пауза"), (t) => api.setPaused(t.info_hash, true))}>
        {L("Pause", "Пауза")}
      </Button>
      <Button size="sm" icon={G.play} onClick={() => run(L("Resume", "Продолжить"), (t) => api.setPaused(t.info_hash, false))}>
        {L("Resume", "Продолжить")}
      </Button>
      <Button size="sm" icon={G.refresh} onClick={() => run(L("Check", "Проверка"), (t) => api.recheck(t.info_hash))}>
        {L("Check", "Проверить")}
      </Button>
      <Button size="sm" icon={G.delete} variant="quiet" onClick={() => askRemove(list.map((t) => t.info_hash))}>
        {L("Remove…", "Убрать…")}
      </Button>
      <IconButton g={G.cancel} label={L("Clear selection (Esc)", "Снять выделение (Esc)")} onClick={() => setPicked([])} />
    </div>
  );
}

export function List() {
  const api = getApi();
  const mode = useStore((s) => s.mode);
  const snap = useStore((s) => s.snap);
  const search = useStore((s) => s.search);
  const setSearch = useStore((s) => s.setSearch);
  const selected = useStore((s) => s.selected[s.mode]);
  const select = useStore((s) => s.select);
  const openDetails = useStore((s) => s.openDetails);
  const openGate = useStore((s) => s.openGate);
  const openCreate = useStore((s) => s.openCreate);
  const askRemove = useStore((s) => s.askRemove);
  const shares = useStore((s) => s.shares);
  const picked = useStore((s) => s.picked);
  const setPicked = useStore((s) => s.setPicked);
  const filter = useStore((s) => s.filter[s.mode]);
  const setFilter = useStore((s) => s.setFilter);
  const sortKey = useStore((s) => s.sort[s.mode]);
  const setSort = useStore((s) => s.setSort);
  const view = useStore((s) => s.view);
  const setView = useStore((s) => s.setView);
  const sideOpen = useStore((s) => s.sideOpen);
  const toggleSide = useStore((s) => s.toggleSide);
  const [menu, setMenu] = useState<{ t: Torrent; x: number; y: number } | null>(null);
  const [cat, setCat] = useState("");
  const openSearch = useStore((s) => s.openSearch);
  const openRss = useStore((s) => s.openRss);
  const listRef = useRef<HTMLDivElement>(null);

  const all = torrentsOf(snap, mode);
  // keep the order steady while speeds wiggle: re-sort only when states, the set or the key change
  const orderKey =
    sortKey === "state" || sortKey === "name" || sortKey === "added" || sortKey === "size"
      ? all.map((t) => `${t.info_hash}:${t.state}:${t.queue_pos}:${t.finished}`).join("|")
      : `${all.length}:${Math.floor(Date.now() / 5000)}`;
  const order = useMemo(() => sorted(all, mode, sortKey).map((t) => t.info_hash), [orderKey, mode, sortKey]); // eslint-disable-line react-hooks/exhaustive-deps
  const byHash = new Map(all.map((t) => [t.info_hash, t]));
  const q = search.trim().toLowerCase();
  const test = filters()[mode].find((f) => f.key === filter)?.test ?? (() => true);
  const cats = [...new Set([...(snap?.settings.categories ?? []).map((c) => c.name), ...all.flatMap((t) => (t.category ? [t.category] : []))])];
  const catOk = (t: Torrent) => !cat || (cat === "\u0000none" ? !t.category : t.category === cat);
  const rows = order
    .map((h) => byHash.get(h))
    .filter((t): t is Torrent => !!t && test(t) && catOk(t) && (!q || t.name.toLowerCase().includes(q)));
  const shareMap = new Map((shares ?? []).map((s) => [s.info_hash, s]));
  const queueNo = new Map(
    all
      .filter((t) => t.state === "queued")
      .sort((a, b) => (a.queue_pos ?? 0) - (b.queue_pos ?? 0))
      .map((t, i) => [t.info_hash, i + 1]),
  );
  const pickedSet = new Set(picked);

  useEffect(() => {
    if (selected) document.getElementById(`row-${selected}`)?.scrollIntoView({ block: "nearest" });
  }, [selected]);

  const onClick: Click = (t, e) => {
    if (e.ctrlKey || e.metaKey) {
      const base = picked.length ? picked : selected && selected !== t.info_hash ? [selected] : [];
      setPicked(base.includes(t.info_hash) ? base.filter((h) => h !== t.info_hash) : [...base, t.info_hash]);
      select(t.info_hash);
    } else if (e.shiftKey && selected) {
      const a = rows.findIndex((x) => x.info_hash === selected);
      const b = rows.findIndex((x) => x.info_hash === t.info_hash);
      if (a >= 0 && b >= 0) setPicked(rows.slice(Math.min(a, b), Math.max(a, b) + 1).map((x) => x.info_hash));
    } else {
      setPicked([]);
      select(t.info_hash);
    }
  };

  const onKey = (e: React.KeyboardEvent) => {
    // a focused button in a row handles its own Enter and Space
    if (e.target !== e.currentTarget) return;
    const i = rows.findIndex((t) => t.info_hash === selected);
    const cur = rows[i];
    if ((e.ctrlKey || e.metaKey) && (e.key === "a" || e.key === "ф")) {
      e.preventDefault();
      setPicked(rows.map((t) => t.info_hash));
    } else if (e.key === "Escape" && picked.length) {
      e.stopPropagation();
      setPicked([]);
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (e.altKey && cur && mode === "intake" && cur.queue_pos != null) {
        const pos = cur.queue_pos + (e.key === "ArrowUp" ? -1 : 1);
        if (pos >= 0) act(L("Couldn't move it in the queue", "Не удалось сдвинуть в очереди"), () => api.moveInQueue(cur.info_hash, pos));
        return;
      }
      const n = Math.max(0, Math.min(rows.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)));
      if (rows[n]) {
        if (e.shiftKey) setPicked(Array.from(new Set([...(picked.length ? picked : cur ? [cur.info_hash] : []), rows[n].info_hash])));
        select(rows[n].info_hash);
      }
    } else if (e.key === "Home" && rows[0]) {
      e.preventDefault();
      select(rows[0].info_hash);
    } else if (e.key === "End" && rows.length) {
      e.preventDefault();
      select(rows[rows.length - 1].info_hash);
    } else if (e.key === "Enter" && cur) {
      openDetails(cur.info_hash);
    } else if (e.key === " " && cur) {
      e.preventDefault();
      const paused = pausedNow(cur);
      act(paused ? L("Couldn't resume", "Не удалось продолжить") : L("Couldn't pause", "Не удалось поставить на паузу"), () => api.setPaused(cur.info_hash, !paused));
    } else if (e.key === "Delete" && (picked.length || cur)) {
      askRemove(picked.length ? picked : [cur!.info_hash]);
    } else if (e.key === "ContextMenu" && cur) {
      const r = document.getElementById(`row-${cur.info_hash}`)?.getBoundingClientRect();
      if (r) setMenu({ t: cur, x: r.left + 40, y: r.bottom });
    }
  };

  const counts = filters()[mode].map((f) => ({ ...f, n: all.filter(f.test).length }));

  return (
    <div className="lcol">
      <div className="lh">
        <h2>{mode === "air" ? L("Seeding", "Раздачи") : L("Downloads", "Загрузки")}</h2>
        <span className="lh-n">{all.length || ""}</span>
        {all.length > 0 && (
          <div className="chips" role="radiogroup" aria-label={L("Show", "Показать")}>
            {counts
              .filter((f) => f.key === "all" || f.n > 0 || f.key === filter)
              .map((f) => (
                <button
                  key={f.key}
                  type="button"
                  role="radio"
                  aria-checked={filter === f.key}
                  className={`chip${filter === f.key ? " on" : ""}${f.key === "attention" ? " chip-bad" : ""}`}
                  onClick={() => setFilter(f.key)}
                >
                  {f.label}
                  <span>{f.n}</span>
                </button>
              ))}
          </div>
        )}
        <div className="sp" />
        {all.length > 4 && (
          <label className="search">
            <Icon g={G.search} />
            <span className="sr">{L("Find by name (Ctrl+F)", "Найти по названию (Ctrl+F)")}</span>
            <input data-search value={search} placeholder={L("Find", "Найти")} onChange={(e) => setSearch(e.target.value)} onKeyDown={(e) => {
                if (e.key === "Escape") {
                  setSearch("");
                  listRef.current?.focus();
                }
              }}
            />
          </label>
        )}
        {mode === "air" && (
          <Button icon={G.create} onClick={() => openCreate(true)} title={L("Create a .torrent from your own folder", "Создать .torrent из своей папки")}>
            {L("Create .torrent", "Создать .torrent")}
          </Button>
        )}
        <Button variant={mode === "air" ? "tint" : "primary"} icon={G.add} onClick={() => openGate({ kind: mode, source: null })} title="Ctrl+O">
          {mode === "air" ? L("Seed files", "Раздать файлы") : L("Add", "Добавить")}
        </Button>
      </div>
      {(all.length > 0 || view === "table") && (
        <div className="lh2">
          {picked.length > 0 ? (
            <Bulk hashes={picked} all={all} />
          ) : (
            <>
              <label className="sortsel">
                <Icon g={G.sort} />
                <span className="sr">{L("Sort", "Порядок")}</span>
                <select className="select" value={sortKey} onChange={(e) => setSort(e.target.value as SortKey)}>
                  {sorts().filter((s) => mode === "intake" || s.key !== "progress").map((s) => (
                    <option key={s.key} value={s.key}>
                      {s.label}
                    </option>
                  ))}
                </select>
              </label>
              {cats.length > 0 && (
                <label className="sortsel">
                  <span className="sr">{L("Category", "Категория")}</span>
                  <select className="select" value={cat} onChange={(e) => setCat(e.target.value)}>
                    <option value="">{L("All categories", "Все категории")}</option>
                    {cats.map((c) => (
                      <option key={c} value={c}>
                        {c}
                      </option>
                    ))}
                    <option value="\u0000none">{L("No category", "Без категории")}</option>
                  </select>
                </label>
              )}
              <span className="muted lh2-hint">{L("Ctrl or Shift + click to select several", "Ctrl или Shift + щелчок — выбрать несколько")}</span>
              <div className="sp" />
              {mode === "intake" && (
                <>
                  <Button size="sm" variant="quiet" icon={G.search} onClick={() => openSearch(true)} title={L("Search your Torznab indexers", "Поиск по вашим индексаторам Torznab")}>
                    {L("Search", "Поиск")}
                  </Button>
                  <Button size="sm" variant="quiet" icon={G.page} onClick={() => openRss(true)} title={L("RSS feeds and auto-download rules", "RSS-ленты и правила автозагрузки")}>
                    RSS
                  </Button>
                </>
              )}
              {view === "table" && (
                <Button size="sm" variant="quiet" icon={G.stats} aria-pressed={sideOpen} onClick={toggleSide}>
                  {sideOpen ? L("Hide summary", "Скрыть сводку") : L("Summary and queue", "Сводка и очередь")}
                </Button>
              )}
              <Segmented
                label={L("List view", "Вид списка")}
                className="seg-sm"
                value={view}
                onChange={setView}
                options={[
                  { value: "rows", label: <><Icon g={G.list} /> {L("Rows", "Строки")}</>, title: L("Rows with details", "Строки с подробностями") },
                  { value: "table", label: <><Icon g={G.table} /> {L("Table", "Таблица")}</>, title: L("Dense table with columns", "Плотная таблица со столбцами") },
                ]}
              />
            </>
          )}
        </div>
      )}
      {all.length === 0 ? (
        <Empty mode={mode} />
      ) : (
        <div
          className={`rows${view === "table" ? " rows-t" : ""}`}
          role="listbox"
          aria-multiselectable="true"
          aria-label={mode === "air" ? L("Seeding", "Раздачи") : L("Downloads", "Загрузки")}
          tabIndex={0}
          ref={listRef}
          onKeyDown={onKey}
          aria-activedescendant={selected ? `row-${selected}` : undefined}
        >
          {view === "table" ? (
            <Table rows={rows} kind={mode} selected={selected} picked={pickedSet} queueNo={queueNo} onClick={onClick} onMenu={(t, x, y) => setMenu({ t, x, y })} />
          ) : (
            rows.map((t) => (
              <Row
                key={t.info_hash}
                t={t}
                selected={t.info_hash === selected}
                picked={pickedSet.has(t.info_hash)}
                share={shareMap.get(t.info_hash)}
                queueNo={queueNo.get(t.info_hash)}
                onClick={onClick}
                onMenu={(t, x, y) => setMenu({ t, x, y })}
              />
            ))
          )}
          {rows.length === 0 && (
            <div className="none">
              {q ? L(`Nothing found for “${search}”.`, `Ничего не нашлось по «${search}».`) : L("Nothing found.", "Ничего не нашлось.")}{" "}
              <button
                type="button"
                className="linkbtn"
                onClick={() => {
                  setSearch("");
                  setFilter("all");
                }}
              >
                {L("Show all", "Показать все")}
              </button>
            </div>
          )}
        </div>
      )}
      {menu && <Menu x={menu.x} y={menu.y} items={rowMenu(menu.t, mode)} onClose={() => setMenu(null)} />}
    </div>
  );
}
