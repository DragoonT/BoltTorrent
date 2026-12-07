import { useEffect, useMemo, useRef, useState } from "react";
import type { Kind, Torrent, WindowShare } from "../api/types";
import { bytes, count, duration, percent, ratio, speed, when } from "../format";
import { copies, line, stateWord, tone } from "../present";
import { act, getApi, torrentsOf, useStore, type Filter, type SortKey } from "../store";
import { Menu, type MenuItem } from "./Menu";
import { Button, G, Icon, IconButton, Segmented } from "./ui";

/** Five cells, one per copy given away; the number says how many exactly. */
function Copies({ t }: { t: Torrent }) {
  const c = copies(t);
  return (
    <div className="copies" title={`Отдано ${bytes(t.uploaded_bytes)} — это ${ratio(c)} от размера`}>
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
    <div className="prog" title={seed != null ? `Роздано ${ratio(copies(t))} из ${ratio(t.ratio_limit ?? 0)}` : percent(share)}>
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
      label: paused ? (t.state === "done" ? "Раздавать дальше, без предела" : "Продолжить") : "Пауза",
      icon: paused ? G.play : G.pause,
      hint: "Пробел",
      run: () => act(paused ? "Не удалось продолжить" : "Не удалось поставить на паузу", () => api.setPaused(t.info_hash, !paused)),
    },
    { label: "Подробнее", icon: G.info, hint: "Enter", run: () => st.openDetails(t.info_hash) },
    { label: "Открыть папку", icon: G.folder, run: () => act("Не удалось открыть папку", () => api.reveal(t.folder)) },
    { label: "Проверить файлы", icon: G.refresh, run: () => act("Не удалось начать проверку", () => api.recheck(t.info_hash)) },
    {
      label: "Сохранить .torrent…",
      icon: G.save,
      run: () =>
        act("Не удалось сохранить .torrent", async () => {
          const path = await api.saveTorrent(t.info_hash, t.name);
          if (path) st.toast(`Сохранено: ${path}`, "ok");
        }),
    },
    { label: "Добавить пиров…", icon: G.people, run: () => st.askAddPeers(t.info_hash) },
  ];
  if (kind === "intake" && !t.finished && t.queue_pos != null) {
    items.push(
      { sep: true },
      {
        label: "Выше в очереди",
        icon: G.chevronUp,
        hint: "Alt+↑",
        disabled: t.queue_pos === 0,
        run: () => act("Не удалось сдвинуть в очереди", () => api.moveInQueue(t.info_hash, (t.queue_pos ?? 0) - 1)),
      },
      {
        label: "Ниже в очереди",
        icon: G.chevronDown,
        hint: "Alt+↓",
        run: () => act("Не удалось сдвинуть в очереди", () => api.moveInQueue(t.info_hash, (t.queue_pos ?? 0) + 1)),
      },
      { label: "Первой в очереди", icon: G.up, run: () => act("Не удалось сдвинуть в очереди", () => api.moveInQueue(t.info_hash, 0)) },
    );
  }
  items.push(
    { sep: true },
    {
      label: kind === "air" ? "Убрать из Эфира…" : "Убрать или удалить…",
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
              {mode === "air" ? "ушло" : "пришло"} {bytes(amount)}
            </span>
          )}
          {t.state !== "seeding" && t.state !== "downloading" && <span className={`row-st st-${tn}`}>{stateWord(t)}</span>}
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
          label={paused ? "Продолжить" : "Пауза"}
          tabIndex={-1}
          onClick={(e) => {
            e.stopPropagation();
            select(t.info_hash);
            act(paused ? "Не удалось продолжить" : "Не удалось поставить на паузу", () => api.setPaused(t.info_hash, !paused));
          }}
        />
        <IconButton
          g={G.folder}
          label="Открыть папку"
          tabIndex={-1}
          onClick={(e) => {
            e.stopPropagation();
            select(t.info_hash);
            act("Не удалось открыть папку", () => api.reveal(t.folder));
          }}
        />
        <IconButton
          g={G.more}
          label="Ещё"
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

const COLS: Record<Kind, Col[]> = {
  air: [
    { key: "state", label: "Состояние", sort: "state", cell: (t) => <span className={`st-${tone(t)}`}>{stateWord(t)}</span> },
    { key: "size", label: "Размер", sort: "size", className: "r", cell: (t) => bytes(t.total_bytes) },
    { key: "up", label: "Отдано", className: "r", cell: (t) => bytes(t.uploaded_bytes) },
    { key: "ratio", label: "Копии", sort: "ratio", className: "r", cell: (t) => ratio(copies(t)) },
    { key: "speed", label: "Отдача", sort: "speed", className: "r", cell: (t) => speed(t.up_bps) },
    { key: "peers", label: "Пиры", className: "r", cell: (t) => (t.peers_connected ? t.peers_connected : "—") },
    { key: "added", label: "Добавлено", sort: "added", className: "r", cell: (t) => when(t.added_unix) },
  ],
  intake: [
    { key: "state", label: "Состояние", sort: "state", cell: (t, q) => <span className={`st-${tone(t)}`}>{t.state === "queued" && q ? `в очереди, ${q}-я` : stateWord(t)}</span> },
    { key: "size", label: "Размер", sort: "size", className: "r", cell: (t) => bytes(t.selected_bytes) },
    { key: "progress", label: "Готово", sort: "progress", className: "r", cell: (t) => percent(shareOf(t).share) },
    { key: "down", label: "Приём", sort: "speed", className: "r", cell: (t) => speed(t.down_bps) },
    { key: "upspeed", label: "Отдача", className: "r", cell: (t) => speed(t.up_bps) },
    { key: "eta", label: "Осталось", className: "r", cell: (t) => (t.eta_secs != null && t.down_bps > 0 ? duration(t.eta_secs) : "—") },
    { key: "peers", label: "Пиры", className: "r", cell: (t) => (t.peers_connected ? t.peers_connected : "—") },
    { key: "ratio", label: "Роздано", sort: "ratio", className: "r", cell: (t) => (t.finished ? `${ratio(copies(t))}${t.ratio_limit != null ? ` / ${ratio(t.ratio_limit)}` : ""}` : "—") },
    { key: "added", label: "Добавлено", sort: "added", className: "r", cell: (t) => when(t.added_unix) },
  ],
};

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
  const cols = COLS[kind];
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
          {head("Название", "name")}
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
          <h3>Здесь будут ваши раздачи</h3>
          <p>
            Перетащите .torrent в окно и укажите папку с файлами. BoltTorrent проверит их и начнёт отдавать — только через
            адаптер, на диск ничего не пишется. Нет .torrent — создайте его из папки.
          </p>
          <div className="empty-b">
            <Button variant="tint" icon={G.add} onClick={() => openGate({ kind: "air", source: null })}>
              Раздать свои файлы
            </Button>
            <Button icon={G.create} onClick={() => openCreate(true)}>
              Создать .torrent
            </Button>
          </div>
        </>
      ) : (
        <>
          <h3>Загрузок пока нет</h3>
          <p>Перетащите .torrent в окно или вставьте magnet- или http-ссылку (Ctrl+V). Всё скачивается через тот же адаптер.</p>
          <Button variant="primary" icon={G.add} onClick={() => openGate({ kind: "intake", source: null })}>
            Добавить загрузку
          </Button>
        </>
      )}
    </div>
  );
}

const ORDER: Record<Torrent["state"], number> = {
  error: 0,
  waiting_adapter: 1,
  checking: 2,
  downloading: 3,
  seeding: 4,
  queued: 5,
  paused: 6,
  done: 7,
};

function sorted(list: Torrent[], kind: Kind, key: SortKey): Torrent[] {
  const by = (f: (t: Torrent) => number) => [...list].sort((a, b) => f(b) - f(a) || a.name.localeCompare(b.name, "ru"));
  switch (key) {
    case "name":
      return [...list].sort((a, b) => a.name.localeCompare(b.name, "ru", { numeric: true }));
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
  return [...list].sort((a, b) => ORDER[a.state] - ORDER[b.state] || b.up_bps - a.up_bps || a.name.localeCompare(b.name, "ru"));
}

const FILTERS: Record<Kind, { key: Filter; label: string; test: (t: Torrent) => boolean }[]> = {
  air: [
    { key: "all", label: "Все", test: () => true },
    { key: "active", label: "Отдают", test: (t) => t.state === "seeding" || t.state === "checking" },
    { key: "waiting", label: "Стоят", test: (t) => ["paused", "waiting_adapter"].includes(t.state) },
    { key: "attention", label: "Ошибки", test: (t) => t.state === "error" },
  ],
  intake: [
    { key: "all", label: "Все", test: () => true },
    { key: "active", label: "Качаются", test: (t) => !t.finished && (t.state === "downloading" || t.state === "checking") },
    { key: "waiting", label: "Ждут", test: (t) => !t.finished && ["queued", "paused", "waiting_adapter"].includes(t.state) },
    { key: "done", label: "Готово", test: (t) => t.finished },
    { key: "attention", label: "Ошибки", test: (t) => t.state === "error" },
  ],
};

const SORTS: { key: SortKey; label: string }[] = [
  { key: "state", label: "по состоянию" },
  { key: "name", label: "по названию" },
  { key: "speed", label: "по скорости" },
  { key: "size", label: "по размеру" },
  { key: "progress", label: "по готовности" },
  { key: "ratio", label: "по отданному" },
  { key: "added", label: "по дате добавления" },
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
    if (failed) toast(`${what}: не получилось для ${count(failed, "раздачи", "раздач", "раздач")}. Откройте их подробности, там причина.`, "error");
  };
  return (
    <div className="bulk" role="toolbar" aria-label="Действия с выбранными">
      <b>Выбрано {list.length}</b>
      <span className="muted">{bytes(list.reduce((a, t) => a + t.selected_bytes, 0))}</span>
      <div className="sp" />
      <Button size="sm" icon={G.pause} onClick={() => run("Пауза", (t) => api.setPaused(t.info_hash, true))}>
        Пауза
      </Button>
      <Button size="sm" icon={G.play} onClick={() => run("Продолжить", (t) => api.setPaused(t.info_hash, false))}>
        Продолжить
      </Button>
      <Button size="sm" icon={G.refresh} onClick={() => run("Проверка", (t) => api.recheck(t.info_hash))}>
        Проверить
      </Button>
      <Button size="sm" icon={G.delete} variant="quiet" onClick={() => askRemove(list.map((t) => t.info_hash))}>
        Убрать…
      </Button>
      <IconButton g={G.cancel} label="Снять выделение (Esc)" onClick={() => setPicked([])} />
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
  const test = FILTERS[mode].find((f) => f.key === filter)?.test ?? (() => true);
  const rows = order
    .map((h) => byHash.get(h))
    .filter((t): t is Torrent => !!t && test(t) && (!q || t.name.toLowerCase().includes(q)));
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
        if (pos >= 0) act("Не удалось сдвинуть в очереди", () => api.moveInQueue(cur.info_hash, pos));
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
      act(paused ? "Не удалось продолжить" : "Не удалось поставить на паузу", () => api.setPaused(cur.info_hash, !paused));
    } else if (e.key === "Delete" && (picked.length || cur)) {
      askRemove(picked.length ? picked : [cur!.info_hash]);
    } else if (e.key === "ContextMenu" && cur) {
      const r = document.getElementById(`row-${cur.info_hash}`)?.getBoundingClientRect();
      if (r) setMenu({ t: cur, x: r.left + 40, y: r.bottom });
    }
  };

  const counts = FILTERS[mode].map((f) => ({ ...f, n: all.filter(f.test).length }));

  return (
    <div className="lcol">
      <div className="lh">
        <h2>{mode === "air" ? "Раздачи" : "Загрузки"}</h2>
        <span className="lh-n">{all.length || ""}</span>
        {all.length > 0 && (
          <div className="chips" role="radiogroup" aria-label="Показать">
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
            <span className="sr">Найти по названию (Ctrl+F)</span>
            <input data-search value={search} placeholder="Найти" onChange={(e) => setSearch(e.target.value)} onKeyDown={(e) => {
                if (e.key === "Escape") {
                  setSearch("");
                  listRef.current?.focus();
                }
              }}
            />
          </label>
        )}
        {mode === "air" && (
          <Button icon={G.create} onClick={() => openCreate(true)} title="Создать .torrent из своей папки">
            Создать .torrent
          </Button>
        )}
        <Button variant={mode === "air" ? "tint" : "primary"} icon={G.add} onClick={() => openGate({ kind: mode, source: null })} title="Ctrl+O">
          {mode === "air" ? "Раздать файлы" : "Добавить"}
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
                <span className="sr">Порядок</span>
                <select className="select" value={sortKey} onChange={(e) => setSort(e.target.value as SortKey)}>
                  {SORTS.filter((s) => mode === "intake" || s.key !== "progress").map((s) => (
                    <option key={s.key} value={s.key}>
                      {s.label}
                    </option>
                  ))}
                </select>
              </label>
              <span className="muted lh2-hint">Ctrl или Shift + щелчок — выбрать несколько</span>
              <div className="sp" />
              {view === "table" && (
                <Button size="sm" variant="quiet" icon={G.stats} aria-pressed={sideOpen} onClick={toggleSide}>
                  {sideOpen ? "Скрыть сводку" : "Сводка и очередь"}
                </Button>
              )}
              <Segmented
                label="Вид списка"
                className="seg-sm"
                value={view}
                onChange={setView}
                options={[
                  { value: "rows", label: <><Icon g={G.list} /> Строки</>, title: "Строки с подробностями" },
                  { value: "table", label: <><Icon g={G.table} /> Таблица</>, title: "Плотная таблица со столбцами" },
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
          aria-label={mode === "air" ? "Раздачи" : "Загрузки"}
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
              Ничего не нашлось{q ? ` по «${search}»` : ""}.{" "}
              <button
                type="button"
                className="linkbtn"
                onClick={() => {
                  setSearch("");
                  setFilter("all");
                }}
              >
                Показать все
              </button>
            </div>
          )}
        </div>
      )}
      {menu && <Menu x={menu.x} y={menu.y} items={rowMenu(menu.t, mode)} onClose={() => setMenu(null)} />}
    </div>
  );
}
