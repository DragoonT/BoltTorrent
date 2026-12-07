import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import type { Category, RssFeed, RssItem, RssRule, Source } from "../api/types";
import { ago, bytes, duration } from "../format";
import { count, L, lang } from "../i18n";
import { act, errorText, getApi, useStore } from "../store";
import { Dialog } from "./Dialog";
import { Button, Check, G, Icon, IconButton, Segmented, Spinner } from "./ui";

type Tab = "items" | "rules";

const sourceOf = (link: string): Source => (/^magnet:/i.test(link.trim()) ? { magnet: link.trim() } : { url: link.trim() });

const fullDate = (unix: number) =>
  new Date(unix * 1000).toLocaleString(lang() === "ru" ? "ru-RU" : "en-GB", { dateStyle: "medium", timeStyle: "short" });

/** What is wrong with a "/regex/" pattern, or null for plain words and a valid pattern. */
function patternError(p: string): string | null {
  const m = /^\/(.+)\/$/.exec(p.trim());
  if (!m) return null;
  try {
    new RegExp(m[1], "i");
    return null;
  } catch (e) {
    return L(`This /regex/ has an error: ${errorText(e)}. Fix it or use plain words.`, `В этом /выражении/ ошибка: ${errorText(e)}. Исправьте его или напишите просто слова.`);
  }
}

function newRule(feed: string | null): RssRule {
  return {
    id: `r-${Date.now().toString(36)}`,
    name: "",
    enabled: true,
    feeds: feed ? [feed] : [],
    must_contain: "",
    must_not_contain: "",
    category: null,
    folder: null,
    paused: false,
  };
}

/** Left and right arrows move between the two tabs, as in a tab list. */
function tabKeys(e: KeyboardEvent<HTMLButtonElement>, other: Tab, set: (t: Tab) => void) {
  if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
  e.preventDefault();
  set(other);
  document.getElementById(`rss-tab-${other}`)?.focus();
}

function AddFeed({ onAdded }: { onAdded: (id: string) => void }) {
  const api = getApi();
  const [url, setUrl] = useState("");
  const [name, setName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const submit = async () => {
    const u = url.trim();
    if (!/^https?:\/\/\S+$/i.test(u)) {
      setError(L("Paste the feed address: it starts with http:// or https://.", "Вставьте адрес ленты: он начинается с http:// или https://."));
      document.getElementById("rss-add-url")?.focus();
      return;
    }
    setError(null);
    setBusy(true);
    const id = await act(L("Couldn't add the feed", "Не удалось добавить ленту"), () => api.rssAddFeed(u, name.trim() || null));
    setBusy(false);
    if (!id) return;
    setUrl("");
    setName("");
    onAdded(id);
  };
  return (
    <form
      className="rss-add"
      onSubmit={(e) => {
        e.preventDefault();
        void submit();
      }}
    >
      <h4>{L("Add a feed", "Добавить ленту")}</h4>
      <label className="field">
        <span>{L("Address", "Адрес")}</span>
        <input
          id="rss-add-url"
          className={`input input-m${error ? " bad" : ""}`}
          value={url}
          placeholder="https://…/rss"
          spellCheck={false}
          autoComplete="off"
          aria-invalid={!!error}
          aria-describedby={error ? "rss-add-e" : undefined}
          onChange={(e) => setUrl(e.target.value)}
        />
      </label>
      {error && (
        <p id="rss-add-e" className="field-err" role="alert">
          {error}
        </p>
      )}
      <label className="field">
        <span>{L("Name, if you want your own", "Название, если нужно своё")}</span>
        <input className="input" value={name} onChange={(e) => setName(e.target.value)} />
      </label>
      <Button type="submit" size="sm" variant="tint" icon={G.add} disabled={busy}>
        {busy ? L("Adding…", "Добавляем…") : L("Add feed", "Добавить ленту")}
      </Button>
    </form>
  );
}

function RuleEditor({
  rule,
  feeds,
  categories,
  errors,
  test,
  testing,
  items,
  onChange,
  onDelete,
  onTest,
}: {
  rule: RssRule;
  feeds: RssFeed[];
  categories: Category[];
  errors: Record<string, string>;
  test: string[] | null;
  testing: boolean;
  items: RssItem[];
  onChange: (p: Partial<RssRule>) => void;
  onDelete: () => void;
  onTest: () => void;
}) {
  const app = useStore((s) => s.app);
  const testBox = useRef<HTMLDivElement>(null);
  // the result sits below the form: bring it into view when it arrives
  useEffect(() => {
    if (test) testBox.current?.scrollIntoView({ block: "nearest" });
  }, [test]);
  const some = rule.feeds.length > 0;
  const mustErr = errors.must ?? patternError(rule.must_contain);
  const notErr = errors.not ?? patternError(rule.must_not_contain);
  const cat = categories.find((c) => c.name === rule.category);
  const matched = test ? items.filter((x) => test.includes(x.id)) : [];
  const unknownCat = rule.category && !cat ? rule.category : null;
  return (
    <div className="rr-ed">
      <label className="field">
        <span>{L("Name", "Название")}</span>
        <input
          id="rr-name"
          className={`input${errors.name ? " bad" : ""}`}
          value={rule.name}
          placeholder={L("For example, Fedora releases", "Например, выпуски Fedora")}
          aria-invalid={!!errors.name}
          aria-describedby={errors.name ? "rr-name-e" : undefined}
          onChange={(e) => onChange({ name: e.target.value })}
        />
      </label>
      {errors.name && (
        <p id="rr-name-e" className="field-err">
          {errors.name}
        </p>
      )}
      <div className="rr-on">
        <Check
          checked={rule.enabled}
          onChange={(enabled) => onChange({ enabled })}
          label={L("On: download new matches by itself", "Включено: само скачивать новые совпадения")}
        />
      </div>

      <div className="field">
        <span id="rr-feeds">{L("Feeds", "Ленты")}</span>
        <Segmented<"all" | "some">
          label={L("Feeds", "Ленты")}
          className="seg-sm rr-seg"
          value={some ? "some" : "all"}
          onChange={(v) => onChange({ feeds: v === "all" ? [] : feeds.slice(0, 1).map((f) => f.id) })}
          options={[
            { value: "all", label: L("All feeds", "Все ленты") },
            { value: "some", label: L("Chosen feeds", "Выбранные") },
          ]}
        />
        {some && (
          <div className="rr-feeds" role="group" aria-labelledby="rr-feeds">
            {feeds.map((f) => {
              const on = rule.feeds.includes(f.id);
              return (
                <Check
                  key={f.id}
                  checked={on}
                  // the last one stays: no feeds would mean every feed
                  disabled={on && rule.feeds.length === 1}
                  onChange={(v) => onChange({ feeds: v ? [...rule.feeds, f.id] : rule.feeds.filter((x) => x !== f.id) })}
                  label={f.name}
                />
              );
            })}
          </div>
        )}
      </div>

      <label className="field">
        <span>{L("Must contain", "Должно содержать")}</span>
        <input
          id="rr-must"
          className={`input input-m${mustErr ? " bad" : ""}`}
          value={rule.must_contain}
          spellCheck={false}
          placeholder={L("fedora workstation", "fedora workstation")}
          aria-invalid={!!mustErr}
          aria-describedby="rr-must-h"
          onChange={(e) => onChange({ must_contain: e.target.value })}
        />
      </label>
      <p id="rr-must-h" className={mustErr ? "field-err" : rule.must_contain.trim() ? "cs rr-h" : "cs rr-h rr-warn"}>
        {mustErr ??
          (rule.must_contain.trim()
            ? L("Words that must all be in the title, or a /regex/.", "Слова, которые все должны быть в названии, или /регулярное выражение/.")
            : L(
                "Empty: every new item of these feeds matches. Words, or a /regex/.",
                "Пусто: подходит каждая новая запись этих лент. Слова или /регулярное выражение/.",
              ))}
      </p>
      <label className="field">
        <span>{L("Must not contain", "Не должно содержать")}</span>
        <input
          id="rr-not"
          className={`input input-m${notErr ? " bad" : ""}`}
          value={rule.must_not_contain}
          spellCheck={false}
          placeholder={L("beta rc", "beta rc")}
          aria-invalid={!!notErr}
          aria-describedby="rr-not-h"
          onChange={(e) => onChange({ must_not_contain: e.target.value })}
        />
      </label>
      <p id="rr-not-h" className={notErr ? "field-err" : "cs rr-h"}>
        {notErr ?? L("Any of these words skips the item. Or a /regex/.", "Любое из этих слов отсеивает запись. Или /регулярное выражение/.")}
      </p>

      <div className="form-row">
        <label className="field">
          <span>{L("Category", "Категория")}</span>
          <select
            className="select"
            value={rule.category ?? ""}
            onChange={(e) => onChange({ category: e.target.value || null })}
          >
            <option value="">{L("none", "без категории")}</option>
            {categories.map((c) => (
              <option key={c.name} value={c.name}>
                {c.name}
              </option>
            ))}
            {unknownCat && <option value={unknownCat}>{unknownCat}</option>}
          </select>
        </label>
        <div className="field grow">
          <span id="rr-folder-l">{L("Save to", "Куда сохранять")}</span>
          <div className="rr-folder" role="group" aria-labelledby="rr-folder-l">
            <span className="rr-folder-t" title={rule.folder ?? undefined}>
              {rule.folder ??
                (cat?.folder
                  ? L(`the category's folder, ${cat.folder}`, `папка категории, ${cat.folder}`)
                  : L("the download folder", "папка загрузок"))}
            </span>
            <Button
              size="sm"
              icon={G.folder}
              onClick={async () => {
                const f = await act(L("Couldn't open the folder picker", "Не удалось открыть выбор папки"), () =>
                  getApi().pickFolder(rule.folder ?? cat?.folder ?? app?.download_dir ?? null),
                );
                if (f) onChange({ folder: f });
              }}
            >
              {L("Choose…", "Выбрать…")}
            </Button>
            {rule.folder && (
              <IconButton g={G.cancel} label={L("Use the usual folder", "Обычная папка")} onClick={() => onChange({ folder: null })} />
            )}
          </div>
        </div>
      </div>
      {categories.length === 0 && (
        <p className="cs rr-h">{L("Categories are made in Settings → Folders.", "Категории создаются в настройках, раздел «Папки».")}</p>
      )}
      <div className="rr-on">
        <Check checked={rule.paused} onChange={(paused) => onChange({ paused })} label={L("Add paused, don't start", "Добавлять на паузе, не запускать")} />
      </div>

      <div className="rr-act">
        <Button icon={G.filter} onClick={onTest} disabled={testing || !!mustErr || !!notErr}>
          {L("Test", "Проверить")}
        </Button>
        {testing && <Spinner small />}
        <span className="sp" />
        <Button variant="quiet" icon={G.delete} onClick={onDelete}>
          {L("Delete rule", "Удалить правило")}
        </Button>
      </div>
      <div role="status" aria-live="polite" ref={testBox}>
        {test && (
          <div className="rr-test">
            {matched.length ? (
              <>
                <b>
                  {L(
                    `${count(matched.length, ["item matches", "items match"], ["запись подходит", "записи подходят", "записей подходит"])} right now:`,
                    `Сейчас ${count(matched.length, ["item matches", "items match"], ["запись подходит", "записи подходят", "записей подходит"])}:`,
                  )}
                </b>
                <ul>
                  {matched.slice(0, 6).map((x) => (
                    <li key={x.id}>
                      {x.title}
                      {x.downloaded && <span className="muted">{L(" · already downloaded", " · уже скачано")}</span>}
                    </li>
                  ))}
                </ul>
                {matched.length > 6 && <span className="muted">{L(`and ${matched.length - 6} more`, `и ещё ${matched.length - 6}`)}</span>}
              </>
            ) : (
              <span>
                {L(
                  "No items match right now. Loosen the words or choose more feeds.",
                  "Сейчас ничего не подходит. Ослабьте условия или выберите больше лент.",
                )}
              </span>
            )}
          </div>
        )}
      </div>
    </div>
  );
}

/** RSS feeds and the rules that download from them, all for Intake. */
export function Rss() {
  const api = getApi();
  const open = useStore((s) => s.rssOpen);
  const openRss = useStore((s) => s.openRss);
  const openGate = useStore((s) => s.openGate);
  const toast = useStore((s) => s.toast);
  const app = useStore((s) => s.app);
  const setApp = useStore((s) => s.setApp);
  const categories = useStore((s) => s.snap?.settings.categories);

  const [feeds, setFeeds] = useState<RssFeed[] | null>(null);
  const [items, setItems] = useState<RssItem[]>([]);
  const [rules, setRules] = useState<RssRule[] | null>(null);
  const [saved, setSaved] = useState("[]");
  const [feed, setFeed] = useState<string | null>(null);
  const [tab, setTab] = useState<Tab>("items");
  const [ruleId, setRuleId] = useState<string | null>(null);
  const [refreshing, setRefreshing] = useState<string | null>(null);
  const [confirm, setConfirm] = useState<string | null>(null);
  const [test, setTest] = useState<{ key: string; ids: string[] } | null>(null);
  const [testing, setTesting] = useState(false);
  const [ruleErr, setRuleErr] = useState<Record<string, Record<string, string>>>({});
  const [failed, setFailed] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const dirty = rules != null && JSON.stringify(rules) !== saved;
  const dirtyRef = useRef(dirty);
  dirtyRef.current = dirty;

  const runTest = async (r: RssRule) => {
    setTesting(true);
    const ids = await act(L("Couldn't test the rule", "Не удалось проверить правило"), () => api.rssTestRule(r));
    setTesting(false);
    if (ids) setTest({ key: JSON.stringify(r), ids });
  };

  useEffect(() => {
    if (!open) return;
    let stop = false;
    setFailed(false);
    const reload = () =>
      act(L("Couldn't read the feeds", "Не удалось прочитать ленты"), () => Promise.all([api.rssFeeds(), api.rssItems(null)])).then((r) => {
        if (stop) return;
        if (!r) return setFailed(true);
        setFailed(false);
        setFeeds(r[0]);
        setItems(r[1]);
      });
    void reload();
    // unsaved rule edits survive closing the window; only a clean list is read again
    if (!dirtyRef.current)
      act(L("Couldn't read the rules", "Не удалось прочитать правила"), () => api.rssRules()).then((r) => {
        if (stop || !r) return;
        setRules(r);
        setSaved(JSON.stringify(r));
        setRuleErr({});
        setRuleId((cur) => (cur && r.some((x) => x.id === cur) ? cur : (r[0]?.id ?? null)));
        // the demo opens a tab from the address (#open=rss&rss=rules, or rss=test to run the first rule)
        const want = api.demo ? new URLSearchParams(location.hash.slice(1)).get("rss") : null;
        if (want === "rules" || want === "test") setTab("rules");
        if (want === "test" && r[0]) setTimeout(() => void runTest(r[0]), 200);
      });
    const off = api.onRssChanged(() => void reload());
    return () => {
      stop = true;
      off();
    };
  }, [open, attempt]); // eslint-disable-line react-hooks/exhaustive-deps

  const names = useMemo(() => new Map((feeds ?? []).map((f) => [f.id, f.name])), [feeds]);
  const shown = useMemo(
    () => items.filter((x) => !feed || x.feed_id === feed).sort((a, b) => (b.pub_unix ?? 0) - (a.pub_unix ?? 0)),
    [items, feed],
  );
  const rule = rules?.find((r) => r.id === ruleId) ?? null;
  const cats = categories ?? [];

  const close = () => {
    setConfirm(null);
    openRss(false);
  };
  const download = (it: RssItem) => {
    openRss(false);
    openGate({ kind: "intake", source: sourceOf(it.link) });
  };
  const refresh = async (id: string | null) => {
    setRefreshing(id ?? "all");
    await act(
      id ? L("Couldn't refresh the feed", "Не удалось обновить ленту") : L("Couldn't refresh the feeds", "Не удалось обновить ленты"),
      () => api.rssRefresh(id),
    );
    setRefreshing(null);
  };
  const setEnabled = (f: RssFeed, enabled: boolean) => {
    setFeeds((cur) => cur && cur.map((x) => (x.id === f.id ? { ...x, enabled } : x)));
    act(L(`Couldn't change “${f.name}”`, `Не удалось изменить «${f.name}»`), () => api.rssSetFeed(f.id, f.name, enabled));
  };
  const remove = async (f: RssFeed) => {
    setConfirm(null);
    const ok = await act(L(`Couldn't remove “${f.name}”`, `Не удалось удалить «${f.name}»`), async () => {
      await api.rssRemoveFeed(f.id);
      return true;
    });
    if (!ok) return;
    if (feed === f.id) setFeed(null);
    toast(L(`Feed “${f.name}” removed`, `Лента «${f.name}» удалена`), "ok");
  };

  const editRule = (p: Partial<RssRule>) => {
    if (!rules || !rule) return;
    setRules(rules.map((r) => (r.id === rule.id ? { ...r, ...p } : r)));
    if (ruleErr[rule.id]) setRuleErr({ ...ruleErr, [rule.id]: {} });
  };
  const addRule = () => {
    const r = newRule(feed);
    setRules([...(rules ?? []), r]);
    setRuleId(r.id);
    setTab("rules");
    setTimeout(() => document.getElementById("rr-name")?.focus(), 0);
  };
  const deleteRule = () => {
    if (!rules || !rule) return;
    const i = rules.indexOf(rule);
    const next = rules.filter((r) => r.id !== rule.id);
    setRules(next);
    setRuleId(next[Math.min(i, next.length - 1)]?.id ?? null);
  };
  const saveRules = async () => {
    if (!rules) return;
    const errs: Record<string, Record<string, string>> = {};
    for (const r of rules) {
      const e: Record<string, string> = {};
      if (!r.name.trim()) e.name = L("Name the rule, for example “Fedora releases”.", "Назовите правило, например «Выпуски Fedora».");
      const m = patternError(r.must_contain);
      if (m) e.must = m;
      const n = patternError(r.must_not_contain);
      if (n) e.not = n;
      if (Object.keys(e).length) errs[r.id] = e;
    }
    setRuleErr(errs);
    const bad = rules.find((r) => errs[r.id]);
    if (bad) {
      setTab("rules");
      setRuleId(bad.id);
      const e = errs[bad.id];
      setTimeout(() => document.getElementById(e.name ? "rr-name" : e.must ? "rr-must" : "rr-not")?.focus(), 0);
      return;
    }
    const next = rules.map((r) => ({ ...r, name: r.name.trim() }));
    const ok = await act(L("Couldn't save the rules", "Не удалось сохранить правила"), async () => {
      await api.rssSetRules(next);
      return true;
    });
    if (!ok) return;
    setRules(next);
    setSaved(JSON.stringify(next));
    toast(L("Rules saved", "Правила сохранены"), "ok");
  };

  const mins = app?.rss_refresh_mins ?? 30;
  const every = [5, 15, 30, 60, 120, 360, 1440];
  if (!every.includes(mins)) every.push(mins);
  every.sort((a, b) => a - b);

  const itemsPanel = () => {
    if (!feeds && failed)
      return (
        <div className="empty">
          <div className="empty-i">
            <Icon g={G.warning} />
          </div>
          <h3>{L("Couldn't read the feeds", "Не удалось прочитать ленты")}</h3>
          <p>{L("BoltTorrent's engine didn't answer. Try again in a moment.", "Движок BoltTorrent не ответил. Повторите через минуту.")}</p>
          <Button variant="primary" icon={G.refresh} onClick={() => setAttempt(attempt + 1)}>
            {L("Try again", "Повторить")}
          </Button>
        </div>
      );
    if (!feeds)
      return (
        <div className="g-wait">
          <Spinner />
          {L("Reading the feeds…", "Читаем ленты…")}
        </div>
      );
    if (feeds.length === 0)
      return (
        <div className="empty">
          <div className="empty-i">
            <Icon g={G.page} />
          </div>
          <h3>{L("No feeds yet", "Лент пока нет")}</h3>
          <p>
            {L(
              "Paste a feed address on the left, for example a tracker's RSS of new releases. Its items show up here, and rules can download them to Intake by themselves.",
              "Вставьте адрес ленты слева — например, RSS новых раздач трекера. Её записи появятся здесь, а правила смогут сами скачивать их в Приёмную.",
            )}
          </p>
          <Button variant="primary" icon={G.add} onClick={() => document.getElementById("rss-add-url")?.focus()}>
            {L("Add a feed", "Добавить ленту")}
          </Button>
        </div>
      );
    if (shown.length === 0)
      return (
        <div className="empty">
          <div className="empty-i">
            <Icon g={G.page} />
          </div>
          <h3>{L("Nothing here yet", "Здесь пока пусто")}</h3>
          <p>
            {L(
              `Refresh now, or wait: feeds are checked every ${duration(mins * 60)}.`,
              `Обновите сейчас или подождите: ленты проверяются раз в ${duration(mins * 60)}.`,
            )}
          </p>
          <Button variant="primary" icon={G.refresh} disabled={!!refreshing} onClick={() => refresh(feed)}>
            {feed ? L("Refresh feed", "Обновить ленту") : L("Refresh all feeds", "Обновить все ленты")}
          </Button>
        </div>
      );
    return (
      <div className="fx-scroll">
        <table className="tbl fx-tbl">
          <thead>
            <tr>
              <th scope="col">{L("Title", "Название")}</th>
              <th scope="col" className="r">
                {L("Size", "Размер")}
              </th>
              <th scope="col">{L("Published", "Опубликовано")}</th>
              <th scope="col" className="r">
                <span className="sr">{L("Action", "Действие")}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {shown.map((it) => (
              <tr key={it.id} className={it.downloaded ? "rss-got" : undefined}>
                <td>
                  <div className="fx-title">{it.title}</div>
                  {!feed && <div className="tbl-sub">{names.get(it.feed_id) ?? ""}</div>}
                </td>
                <td className="r nw">{it.size != null ? bytes(it.size) : "—"}</td>
                <td className="nw" title={it.pub_unix ? fullDate(it.pub_unix) : undefined}>
                  {it.pub_unix ? ago(it.pub_unix) : "—"}
                </td>
                <td className="r nw">
                  <div className="fx-act">
                    {it.downloaded && (
                      <span className="fx-done">
                        <Icon g={G.check} />
                        {L("Downloaded", "Скачано")}
                      </span>
                    )}
                    <Button
                      size="sm"
                      variant={it.downloaded ? "quiet" : "tint"}
                      icon={G.download}
                      aria-label={L(`Download ${it.title}`, `Скачать ${it.title}`)}
                      onClick={() => download(it)}
                    >
                      {L("Download", "Скачать")}
                    </Button>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    );
  };

  const rulesPanel = () => {
    if (!rules)
      return (
        <div className="g-wait">
          <Spinner />
          {L("Reading the rules…", "Читаем правила…")}
        </div>
      );
    if (rules.length === 0)
      return (
        <div className="empty">
          <div className="empty-i">
            <Icon g={G.filter} />
          </div>
          <h3>{L("No rules yet", "Правил пока нет")}</h3>
          <p>
            {L(
              "A rule downloads new feed items whose titles match it, straight to Intake, while BoltTorrent runs.",
              "Правило само скачивает новые записи лент с подходящим названием прямо в Приёмную, пока BoltTorrent работает.",
            )}
          </p>
          <Button variant="primary" icon={G.add} onClick={addRule}>
            {L("Add rule", "Добавить правило")}
          </Button>
        </div>
      );
    return (
      <div className="rr">
        <div className="rr-list">
          <ul aria-label={L("Rules", "Правила")}>
            {rules.map((r) => (
              <li key={r.id}>
                <button
                  type="button"
                  className={`rr-item${r.id === ruleId ? " on" : ""}${r.enabled ? "" : " off"}`}
                  aria-current={r.id === ruleId ? "true" : undefined}
                  onClick={() => setRuleId(r.id)}
                >
                  <b>{r.name.trim() || L("Unnamed rule", "Правило без названия")}</b>
                  <small>
                    {r.enabled ? "" : L("off · ", "выключено · ")}
                    {r.must_contain.trim() || L("every item", "все записи")}
                  </small>
                  {ruleErr[r.id] && Object.keys(ruleErr[r.id]).length > 0 && <Icon g={G.warning} className="rr-bad" />}
                </button>
              </li>
            ))}
          </ul>
          <Button size="sm" icon={G.add} onClick={addRule}>
            {L("Add rule", "Добавить правило")}
          </Button>
        </div>
        {rule ? (
          <RuleEditor
            key={rule.id}
            rule={rule}
            feeds={feeds ?? []}
            categories={cats}
            errors={ruleErr[rule.id] ?? {}}
            test={test && test.key === JSON.stringify(rule) ? test.ids : null}
            testing={testing}
            items={items}
            onChange={editRule}
            onDelete={deleteRule}
            onTest={() => runTest(rule)}
          />
        ) : (
          <p className="cs">{L("Choose a rule on the left.", "Выберите правило слева.")}</p>
        )}
      </div>
    );
  };

  return (
    <Dialog
      open={open}
      onClose={close}
      width={1060}
      className="gate-intake fx-dlg"
      title={L("RSS feeds", "RSS-ленты")}
      sub={L(
        "New releases from feeds, and rules that download them to Intake by themselves. Air never uses RSS.",
        "Новинки из лент и правила, которые сами качают их в Приёмную. Эфир RSS не использует.",
      )}
      footer={
        <>
          <label className="rss-every">
            <span>{L("Check feeds every", "Проверять ленты раз в")}</span>
            <select
              className="select"
              value={mins}
              onChange={(e) => {
                if (!app) return;
                const next = { ...app, rss_refresh_mins: Number(e.target.value) };
                setApp(next);
                act(L("Couldn't save the settings", "Не удалось сохранить настройки"), () => api.setAppSettings(next));
              }}
            >
              {every.map((m) => (
                <option key={m} value={m}>
                  {duration(m * 60)}
                </option>
              ))}
            </select>
          </label>
          <span className="sp" />
          {dirty && <span className="set-unsaved">{L("Rule changes aren't saved yet", "Изменения правил ещё не сохранены")}</span>}
          {(tab === "rules" || dirty) && (
            <Button variant="primary" icon={G.save} disabled={!dirty} onClick={saveRules}>
              {L("Save rules", "Сохранить правила")}
            </Button>
          )}
          <Button onClick={close}>{L("Close", "Закрыть")}</Button>
        </>
      }
    >
      <div className="rss">
        <section className="rss-side" aria-labelledby="rss-feeds-h">
          <div className="rss-h">
            <h3 id="rss-feeds-h">{L("Feeds", "Ленты")}</h3>
            <span className="sp" />
            {refreshing === "all" ? (
              <Spinner small />
            ) : (
              <IconButton
                g={G.refresh}
                label={L("Refresh all feeds", "Обновить все ленты")}
                disabled={!feeds?.length || !!refreshing}
                onClick={() => refresh(null)}
              />
            )}
          </div>
          <ul className="rss-feeds">
            {!!feeds?.length && (
              <li className={`rss-f${feed === null ? " on" : ""}`}>
                <button type="button" className="rss-f-b" aria-pressed={feed === null} onClick={() => setFeed(null)}>
                  <b>{L("All feeds", "Все ленты")}</b>
                  <small>{count(items.length, ["item", "items"], ["запись", "записи", "записей"])}</small>
                </button>
              </li>
            )}
            {feeds?.map((f) => (
              <li key={f.id} className={`rss-f${feed === f.id ? " on" : ""}${f.enabled ? "" : " off"}`}>
                <button
                  type="button"
                  className="rss-f-b"
                  aria-pressed={feed === f.id}
                  title={f.url}
                  onClick={() => setFeed(feed === f.id ? null : f.id)}
                >
                  <b>{f.name}</b>
                  <small>
                    {f.enabled ? count(f.items, ["item", "items"], ["запись", "записи", "записей"]) : L("not checked", "не проверяется")}
                    {" · "}
                    <span className="nw">
                      {f.last_unix ? L(`refreshed ${ago(f.last_unix)}`, `обновлена ${ago(f.last_unix)}`) : L("not refreshed yet", "ещё не обновлялась")}
                    </span>
                  </small>
                  {f.error && (
                    <small className="rss-err">
                      {f.error.replace(/\.$/, "")}. {L("Check the address, or refresh later.", "Проверьте адрес или обновите позже.")}
                    </small>
                  )}
                </button>
                <div className="rss-f-a">
                  <span title={f.enabled ? L("Checked for new items", "Проверяется") : L("Not checked", "Не проверяется")}>
                    <Check
                      checked={f.enabled}
                      onChange={(v) => setEnabled(f, v)}
                      label={<span className="sr">{L(`Check “${f.name}” for new items`, `Проверять «${f.name}»`)}</span>}
                    />
                  </span>
                  {refreshing === f.id ? (
                    <Spinner small />
                  ) : (
                    <IconButton
                      g={G.refresh}
                      label={L(`Refresh “${f.name}”`, `Обновить «${f.name}»`)}
                      disabled={!!refreshing}
                      onClick={() => refresh(f.id)}
                    />
                  )}
                  <IconButton
                    id={`rss-del-${f.id}`}
                    g={G.delete}
                    label={L(`Remove “${f.name}”`, `Удалить «${f.name}»`)}
                    onClick={() => setConfirm(f.id)}
                  />
                </div>
                {confirm === f.id && (
                  <div className="rss-confirm" role="group" aria-label={L(`Remove “${f.name}”?`, `Удалить «${f.name}»?`)}>
                    <span>{L("Remove this feed and its items? Downloads stay.", "Удалить ленту и её записи? Загрузки останутся.")}</span>
                    <div>
                      <Button size="sm" variant="danger" autoFocus onClick={() => remove(f)}>
                        {L("Remove", "Удалить")}
                      </Button>
                      <Button
                        size="sm"
                        onClick={() => {
                          setConfirm(null);
                          // back to the button that asked, so the keyboard doesn't lose its place
                          setTimeout(() => document.getElementById(`rss-del-${f.id}`)?.focus(), 0);
                        }}
                      >
                        {L("Cancel", "Отмена")}
                      </Button>
                    </div>
                  </div>
                )}
              </li>
            ))}
          </ul>
          <AddFeed
            onAdded={(id) => {
              setFeed(id);
              setTab("items");
              void refresh(id);
            }}
          />
        </section>

        <section className="rss-main" aria-label={tab === "items" ? L("Items", "Записи") : L("Rules", "Правила")}>
          <div className="fx-tabs" role="tablist" aria-label={L("RSS view", "Раздел RSS")}>
            <button
              id="rss-tab-items"
              type="button"
              role="tab"
              aria-selected={tab === "items"}
              aria-controls="rss-panel"
              tabIndex={tab === "items" ? 0 : -1}
              className={tab === "items" ? "on" : ""}
              onClick={() => setTab("items")}
              onKeyDown={(e) => tabKeys(e, "rules", setTab)}
            >
              {L("Items", "Записи")}
              <span>{shown.length}</span>
            </button>
            <button
              id="rss-tab-rules"
              type="button"
              role="tab"
              aria-selected={tab === "rules"}
              aria-controls="rss-panel"
              tabIndex={tab === "rules" ? 0 : -1}
              className={tab === "rules" ? "on" : ""}
              onClick={() => setTab("rules")}
              onKeyDown={(e) => tabKeys(e, "items", setTab)}
            >
              {L("Rules", "Правила")}
              <span>{rules?.length ?? 0}</span>
            </button>
            <span className="sp" />
            {tab === "items" && feed && <span className="fx-tabs-note">{names.get(feed)}</span>}
          </div>
          <div id="rss-panel" role="tabpanel" aria-labelledby={`rss-tab-${tab}`} className="rss-panel">
            {tab === "items" ? itemsPanel() : rulesPanel()}
          </div>
        </section>
      </div>
    </Dialog>
  );
}
