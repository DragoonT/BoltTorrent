import { useEffect, useMemo, useRef, useState } from "react";
import type { Indexer, SearchResponse, SearchResult, Source } from "../api/types";
import { bytes, when } from "../format";
import { count, L, lang } from "../i18n";
import { act, getApi, useStore } from "../store";
import { Dialog } from "./Dialog";
import { openSettingsAt } from "./Settings";
import { Button, G, Icon, Spinner } from "./ui";

type SortKey = "seeders" | "size" | "date";

const sourceOf = (link: string): Source => (/^magnet:/i.test(link.trim()) ? { magnet: link.trim() } : { url: link.trim() });

const fullDate = (unix: number) =>
  new Date(unix * 1000).toLocaleString(lang() === "ru" ? "ru-RU" : "en-GB", { dateStyle: "medium", timeStyle: "short" });

const keyOf: Record<SortKey, (r: SearchResult) => number | null> = {
  seeders: (r) => r.seeders,
  size: (r) => r.size,
  date: (r) => r.pub_unix,
};

/** Search in the owner's Torznab indexers (Jackett, Prowlarr); what is picked downloads to Intake. */
export function Search() {
  const api = getApi();
  const open = useStore((s) => s.searchOpen);
  const openSearch = useStore((s) => s.openSearch);
  const openGate = useStore((s) => s.openGate);
  const [indexers, setIndexers] = useState<Indexer[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const [q, setQ] = useState("");
  const [asked, setAsked] = useState("");
  const [busy, setBusy] = useState(false);
  const [res, setRes] = useState<SearchResponse | null>(null);
  const [sort, setSort] = useState<SortKey>("seeders");
  const seq = useRef(0);
  const demoRan = useRef(false);

  const run = async (text = q) => {
    const query = text.trim();
    if (!query) return;
    const id = ++seq.current;
    setBusy(true);
    setAsked(query);
    const r = await act(L("Couldn't search", "Не удалось выполнить поиск"), () => api.search(query, null));
    // an older search that answers late doesn't replace a newer one
    if (id !== seq.current) return;
    setBusy(false);
    if (r) setRes(r);
  };

  useEffect(() => {
    if (!open) return;
    let stop = false;
    setFailed(false);
    (async () => {
      // the demo can start without indexers (#open=search&indexers=none) or with a query (&q=ubuntu)
      const p = api.demo && !demoRan.current ? new URLSearchParams(location.hash.slice(1)) : null;
      if (p?.get("indexers") === "none") await api.setIndexers([]);
      const list = await act(L("Couldn't read the indexers", "Не удалось прочитать индексаторы"), () => api.indexers());
      if (stop) return;
      if (!list) {
        setFailed(true);
        return;
      }
      setIndexers(list);
      const demoQ = p?.get("q");
      demoRan.current = true;
      if (demoQ && list?.some((x) => x.enabled)) {
        setQ(demoQ);
        void run(demoQ);
      }
    })();
    return () => {
      stop = true;
    };
  }, [open, attempt]); // eslint-disable-line react-hooks/exhaustive-deps

  const rows = useMemo(() => {
    if (!res) return [];
    const k = keyOf[sort];
    // biggest, most seeded or newest first; unknown values last
    return [...res.results].sort((a, b) => (k(b) ?? -1) - (k(a) ?? -1));
  }, [res, sort]);

  const toSettings = () => {
    openSearch(false);
    openSettingsAt("search");
  };
  const download = (r: SearchResult) => {
    openSearch(false);
    openGate({ kind: "intake", source: sourceOf(r.link) });
  };

  const enabled = indexers?.filter((x) => x.enabled) ?? [];
  const head = (label: string, key?: SortKey, right = false) => (
    <th scope="col" className={right ? "r" : undefined} aria-sort={key && key === sort ? "descending" : undefined}>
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

  let body: React.ReactNode;
  if (!indexers && failed)
    body = (
      <div className="empty">
        <div className="empty-i">
          <Icon g={G.warning} />
        </div>
        <h3>{L("Couldn't read the indexers", "Не удалось прочитать индексаторы")}</h3>
        <p>{L("BoltTorrent's engine didn't answer. Try again in a moment.", "Движок BoltTorrent не ответил. Повторите через минуту.")}</p>
        <Button variant="primary" icon={G.refresh} onClick={() => setAttempt(attempt + 1)}>
          {L("Try again", "Повторить")}
        </Button>
      </div>
    );
  else if (!indexers)
    body = (
      <div className="g-wait">
        <Spinner />
        {L("Reading the indexers…", "Читаем индексаторы…")}
      </div>
    );
  else if (indexers.length === 0 || enabled.length === 0)
    body = (
      <div className="empty">
        <div className="empty-i">
          <Icon g={G.search} />
        </div>
        <h3>{indexers.length === 0 ? L("No indexers yet", "Индексаторов пока нет") : L("All indexers are off", "Все индексаторы выключены")}</h3>
        <p>
          {indexers.length === 0
            ? L(
                "Add a Torznab indexer (Jackett or Prowlarr) in Settings → Search. Then search here and download what you pick to Intake.",
                "Добавьте индексатор Torznab (Jackett или Prowlarr) в настройках, раздел «Поиск». Потом ищите здесь и скачивайте выбранное в Приёмную.",
              )
            : L("Turn one on in Settings → Search to search here.", "Включите хотя бы один в настройках, раздел «Поиск», чтобы искать здесь.")}
        </p>
        <Button variant="primary" icon={G.settings} onClick={toSettings}>
          {indexers.length === 0 ? L("Add an indexer", "Добавить индексатор") : L("Open search settings", "Открыть настройки поиска")}
        </Button>
      </div>
    );
  else
    body = (
      <>
        <form
          className="sx-bar"
          role="search"
          onSubmit={(e) => {
            e.preventDefault();
            void run();
          }}
        >
          <label className="search sx-q">
            <Icon g={G.search} />
            <span className="sr">{L("Search for", "Что искать")}</span>
            <input
              value={q}
              autoFocus
              placeholder={L("Name of a release, such as ubuntu 24.04", "Название раздачи, например ubuntu 24.04")}
              onChange={(e) => setQ(e.target.value)}
            />
          </label>
          <Button type="submit" variant="primary" icon={busy ? undefined : G.search} disabled={busy || !q.trim()}>
            {busy && <Spinner small />}
            {busy ? L("Searching…", "Ищем…") : L("Search", "Найти")}
          </Button>
        </form>
        {res && res.errors.length > 0 && (
          <div className="sx-errs" role="alert">
            {res.errors.map((e) => (
              <div key={e.indexer} className="g-err">
                <Icon g={G.warning} />
                <span>
                  <b>{e.indexer}</b>: {e.error.replace(/\.$/, "")}.{" "}
                  {L("Check that it's running, and its address and API key in ", "Проверьте, что он запущен, и его адрес и API-ключ в ")}
                  <button type="button" className="linkbtn" onClick={toSettings}>
                    {L("Settings → Search", "настройках поиска")}
                  </button>
                  .
                </span>
              </div>
            ))}
          </div>
        )}
        {!res ? (
          <div className="empty sx-hint">
            <div className="empty-i">
              <Icon g={G.search} />
            </div>
            <h3>{L("What are you looking for?", "Что ищем?")}</h3>
            <p>
              {L(
                `Type a name and press Enter. BoltTorrent asks ${count(enabled.length, ["indexer", "indexers"], ["индексатор", "индексатора", "индексаторов"])}: ${enabled.map((x) => x.name).join(", ")}.`,
                `Введите название и нажмите Enter. BoltTorrent спросит ${enabled.length === 1 ? "индексатор" : count(enabled.length, ["indexer", "indexers"], ["индексатор", "индексатора", "индексаторов"])}: ${enabled.map((x) => x.name).join(", ")}.`,
              )}
            </p>
          </div>
        ) : rows.length === 0 ? (
          <div className="empty sx-hint">
            <div className="empty-i">
              <Icon g={G.search} />
            </div>
            <h3>{L(`Nothing found for “${asked}”`, `По запросу «${asked}» ничего нет`)}</h3>
            <p>
              {res.errors.length
                ? L("Try fewer or other words. Some indexers didn't answer: see above.", "Попробуйте меньше слов или другие. Часть индексаторов не ответила — см. выше.")
                : L("Try fewer or other words.", "Попробуйте меньше слов или другие.")}
            </p>
          </div>
        ) : (
          <div className={`fx-scroll${busy ? " sx-stale" : ""}`}>
            <table className="tbl fx-tbl">
              <thead>
                <tr>
                  {head(L("Title", "Название"))}
                  {head(L("Size", "Размер"), "size", true)}
                  {head(L("Seeders", "Сиды"), "seeders", true)}
                  {head(L("Leechers", "Личи"), undefined, true)}
                  {head(L("Indexer", "Индексатор"))}
                  {head(L("Date", "Дата"), "date")}
                  <th scope="col" className="r">
                    <span className="sr">{L("Action", "Действие")}</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {rows.map((r, i) => (
                  <tr key={`${r.link}-${i}`}>
                    <td>
                      <div className="fx-title">{r.title}</div>
                    </td>
                    <td className="r nw">{r.size != null ? bytes(r.size) : "—"}</td>
                    <td className="r nw">
                      <span className={r.seeders ? "st-green" : "dim"}>{r.seeders ?? "—"}</span>
                    </td>
                    <td className="r nw">{r.leechers ?? "—"}</td>
                    <td className="nw sx-ix" title={r.indexer}>
                      {r.indexer}
                    </td>
                    <td className="nw" title={r.pub_unix ? fullDate(r.pub_unix) : undefined}>
                      {r.pub_unix ? when(r.pub_unix) : "—"}
                    </td>
                    <td className="r nw">
                      <Button
                        size="sm"
                        variant="tint"
                        icon={G.download}
                        aria-label={L(`Download ${r.title}`, `Скачать ${r.title}`)}
                        onClick={() => download(r)}
                      >
                        {L("Download", "Скачать")}
                      </Button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </>
    );

  return (
    <Dialog
      open={open}
      onClose={() => openSearch(false)}
      width={1060}
      className="gate-intake fx-dlg"
      title={L("Search", "Поиск")}
      sub={L(
        "In your Torznab indexers, such as Jackett or Prowlarr. What you pick downloads to Intake; Air never searches.",
        "По вашим индексаторам Torznab, например Jackett или Prowlarr. Выбранное качается в Приёмную; Эфир в поиске не участвует.",
      )}
      footer={
        <>
          <span className="g-sum">
            {res && rows.length > 0
              ? L(
                  `${count(rows.length, ["result", "results"], ["результат", "результата", "результатов"])} for “${asked}”`,
                  `${count(rows.length, ["result", "results"], ["результат", "результата", "результатов"])} по запросу «${asked}»`,
                )
              : ""}
          </span>
          {indexers && indexers.length > 0 && (
            <Button variant="quiet" icon={G.settings} onClick={toSettings}>
              {L("Edit indexers", "Изменить индексаторы")}
            </Button>
          )}
          <Button onClick={() => openSearch(false)}>{L("Close", "Закрыть")}</Button>
        </>
      }
    >
      <div className="sx">{body}</div>
    </Dialog>
  );
}
