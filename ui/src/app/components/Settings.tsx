import { useEffect, useId, useState, type ReactNode } from "react";
import { create } from "zustand";
import type {
  AdapterInfo,
  AppSettings,
  Associations,
  Category,
  Encryption,
  EngineOptions,
  EngineSettings,
  Indexer,
  NetworkSettings,
  Schedule,
  ThemePref,
} from "../api/types";
import { speed, weekdayShort } from "../format";
import { L, lang, plural, setLang, type Lang } from "../i18n";
import { act, getApi, useStore } from "../store";
import { Dialog } from "./Dialog";
import { Button, Check, G, Icon, IconButton, Segmented, Spinner } from "./ui";

export type SettingsSection =
  | "general"
  | "windows"
  | "speed"
  | "schedule"
  | "connections"
  | "network"
  | "privacy"
  | "folders"
  | "search"
  | "access"
  | "logs"
  | "keys";
type Section = SettingsSection;

const ALL: Section[] = [
  "general",
  "windows",
  "speed",
  "schedule",
  "connections",
  "network",
  "privacy",
  "folders",
  "search",
  "access",
  "logs",
  "keys",
];

const sections = (): { key: Section; label: string }[] => [
  { key: "general", label: L("General", "Общие") },
  { key: "windows", label: L("Windows", "Windows") },
  { key: "speed", label: L("Speed", "Скорость") },
  { key: "schedule", label: L("Schedule", "Расписание") },
  { key: "connections", label: L("Connections", "Соединения") },
  { key: "network", label: L("Network", "Сеть") },
  { key: "privacy", label: L("Privacy", "Приватность") },
  { key: "folders", label: L("Folders", "Папки") },
  { key: "search", label: L("Search", "Поиск") },
  { key: "access", label: L("Access", "Доступ") },
  { key: "logs", label: L("Log", "Журнал") },
  { key: "keys", label: L("Shortcuts", "Клавиши") },
];

// The open section lives outside the dialog, so other windows can open Settings at one of them.
const useSection = create<{ section: Section | null }>(() => ({ section: null }));

/** Opens Settings at a section, for example the search window sends the reader to "search". */
export function openSettingsAt(section: SettingsSection) {
  useSection.setState({ section });
  useStore.getState().openSettings(true);
}

/** The demo opens a section from the address (#open=settings&section=network) for screenshots. */
function hashSection(): Section | null {
  const s = new URLSearchParams(location.hash.slice(1)).get("section") as Section | null;
  return s && ALL.includes(s) ? s : null;
}

const fmt = (n: number) => n.toLocaleString(lang() === "ru" ? "ru-RU" : "en-US");
const leaf = (path: string) => path.split(/[\\/]/).filter(Boolean).pop() ?? path;
const samePath = (a: string, b: string) => a.replace(/[\\/]+$/, "").toLowerCase() === b.replace(/[\\/]+$/, "").toLowerCase();

/** Every engine option as it is now, with some changed: set_engine_options takes all of them. */
function engineOptions(p: Partial<EngineOptions>): EngineOptions {
  // read at call time, not from the render, so two quick edits don't undo each other
  const s = useStore.getState().snap?.settings as EngineSettings;
  return {
    peerLimitGlobal: s.peer_limit_global,
    peerLimitDefault: s.peer_limit_default,
    maxActiveSeeds: s.max_active_seeds,
    defaultSeedTimeMins: s.default_seed_time_mins,
    moveCompletedTo: s.move_completed_to,
    blocklist: s.blocklist,
    intakeProxy: s.intake_proxy,
    ...p,
  };
}

const saveEngine = (what: string, p: Partial<EngineOptions>) => act(what, () => getApi().setEngineOptions(engineOptions(p)));

const pickFolder = (start: string | null) =>
  act(L("Couldn't open the folder picker", "Не удалось открыть выбор папки"), () => getApi().pickFolder(start));

/** A whole number or "no limit", applied on Enter or when the field loses focus. */
function NumberSetting({
  label,
  hint,
  value,
  onSave,
  unit,
  min,
  max,
  empty,
  bad,
}: {
  label: string;
  hint: ReactNode;
  value: number | null;
  onSave: (v: number | null) => void;
  unit?: string;
  min: number;
  max: number;
  empty: string;
  bad: string;
}) {
  const id = useId();
  const [text, setText] = useState(value == null ? "" : String(value));
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    setText(value == null ? "" : String(value));
    setError(null);
  }, [value]);
  const save = () => {
    const t = text.trim();
    if (t === "") {
      setError(null);
      if (value != null) onSave(null);
      return;
    }
    const n = Number(t);
    if (!Number.isInteger(n) || n < min || n > max) {
      setError(bad);
      return;
    }
    setError(null);
    if (n !== value) onSave(n);
  };
  return (
    <div className="set-row">
      <div>
        <label htmlFor={id}>
          <b>{label}</b>
        </label>
        <small id={`${id}h`} className={error ? "set-err" : undefined}>
          {error ?? hint}
        </small>
      </div>
      <div className="lim">
        <input
          id={id}
          className={`input${error ? " bad" : ""}`}
          inputMode="numeric"
          value={text}
          placeholder={empty}
          aria-invalid={!!error}
          aria-describedby={`${id}h`}
          onChange={(e) => setText(e.target.value)}
          onBlur={save}
          onKeyDown={(e) => e.key === "Enter" && save()}
        />
        <span className="muted lim-u" aria-hidden={!unit}>
          {unit}
        </span>
      </div>
    </div>
  );
}

/** A speed cap: "no limit" or a number of KiB/s. */
function Limit(p: { label: string; hint: string; value: number | null; onSave: (v: number | null) => void }) {
  return (
    <NumberSetting
      {...p}
      unit={L("KiB/s", "КиБ/с")}
      min={16}
      max={10_000_000}
      empty={L("no limit", "без предела")}
      bad={L("Enter a whole number of KiB/s from 16 up, or leave it empty for no limit.", "Целое число КиБ/с от 16, или пусто — без предела.")}
    />
  );
}

/** A line of text over the whole width (an address, a path, a command); empty means off. */
function TextSetting({
  label,
  hint,
  value,
  placeholder,
  check,
  onSave,
  children,
}: {
  label: string;
  hint: ReactNode;
  value: string | null;
  placeholder?: string;
  /** Returns what is wrong with a non-empty value, or null. */
  check?: (t: string) => string | null;
  onSave: (v: string | null) => void;
  children?: ReactNode;
}) {
  const id = useId();
  const [text, setText] = useState(value ?? "");
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    setText(value ?? "");
    setError(null);
  }, [value]);
  const save = () => {
    const t = text.trim();
    const e = t && check ? check(t) : null;
    setError(e);
    if (e) return;
    if ((t || null) !== value) onSave(t || null);
  };
  return (
    <div className="set-block">
      <label htmlFor={id}>
        <b>{label}</b>
      </label>
      <div className="set-line">
        <input
          id={id}
          className={`input input-m${error ? " bad" : ""}`}
          value={text}
          placeholder={placeholder}
          spellCheck={false}
          autoComplete="off"
          aria-invalid={!!error}
          aria-describedby={`${id}h`}
          onChange={(e) => setText(e.target.value)}
          onBlur={save}
          onKeyDown={(e) => e.key === "Enter" && save()}
        />
        {children}
      </div>
      <small id={`${id}h`} className={error ? "set-err" : undefined}>
        {error ?? hint}
      </small>
    </div>
  );
}

/** A switch with a title and a line of explanation, as one settings row. */
function Toggle({ checked, onChange, title, text }: { checked: boolean; onChange: (v: boolean) => void; title: string; text: ReactNode }) {
  return (
    <div className="set-row">
      <Check
        checked={checked}
        onChange={onChange}
        label={
          <span className="set-check">
            <b>{title}</b>
            <small>{text}</small>
          </span>
        }
      />
    </div>
  );
}

// ---- folders -----------------------------------------------------------------------------

/** The old single watch folder stays the first entry; the rest live in watch_dirs. */
function WatchFolders({ app, save }: { app: AppSettings; save: (a: AppSettings) => void }) {
  const toast = useStore((s) => s.toast);
  const dirs = [app.watch_dir, ...app.watch_dirs].filter(Boolean);
  const remove = (i: number) => {
    if (app.watch_dir && i === 0) {
      const [first = "", ...rest] = app.watch_dirs;
      save({ ...app, watch_dir: first, watch_dirs: rest });
    } else {
      const j = app.watch_dir ? i - 1 : i;
      save({ ...app, watch_dirs: app.watch_dirs.filter((_, k) => k !== j) });
    }
  };
  const add = async () => {
    const f = await pickFolder(dirs[dirs.length - 1] ?? null);
    if (!f) return;
    if (dirs.some((d) => samePath(d, f))) {
      toast(L("This folder is already watched", "За этой папкой уже следим"), "info");
      return;
    }
    if (!app.watch_dir) save({ ...app, watch_dir: f });
    else save({ ...app, watch_dirs: [...app.watch_dirs, f] });
  };
  return (
    <div className="set-group">
      <Check
        checked={app.watch_enabled}
        onChange={(watch_enabled) => save({ ...app, watch_enabled })}
        label={
          <span className="set-check">
            <b>{L("Add .torrent files from watched folders", "Добавлять .torrent из папок слежения")}</b>
            <small>
              {L(
                "Each new .torrent in these folders is added to Intake and starts downloading to the download folder. The file is renamed to .added.",
                "Каждый новый .torrent в этих папках сам добавится в Приёмную и начнёт качаться в папку загрузок. Файл переименуется в .added.",
              )}
            </small>
          </span>
        }
      />
      <ul className={`set-list${app.watch_enabled ? "" : " set-dim"}`} aria-label={L("Watched folders", "Папки слежения")}>
        {dirs.length === 0 && <li className="set-none">{L("No folders yet. Add one below.", "Папок пока нет. Добавьте ниже.")}</li>}
        {dirs.map((d, i) => (
          <li key={d} className="set-item">
            <Icon g={G.folder} />
            <span className="set-item-t" title={d}>
              <b>{d}</b>
            </span>
            <IconButton
              g={G.delete}
              label={L(`Stop watching ${d}`, `Перестать следить за ${d}`)}
              onClick={() => remove(i)}
            />
          </li>
        ))}
      </ul>
      <div className="set-bar">
        <Button size="sm" icon={G.add} onClick={add}>
          {L("Add folder…", "Добавить папку…")}
        </Button>
      </div>
    </div>
  );
}

function Categories({ list }: { list: Category[] }) {
  const api = getApi();
  const [name, setName] = useState("");
  const [folder, setFolder] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const put = (next: Category[]) =>
    act(L("Couldn't save the categories", "Не удалось сохранить категории"), async () => {
      await api.setCategories(next);
      return true;
    });
  const add = async () => {
    const n = name.trim();
    if (!n) return setError(L("Type a name for the new category.", "Введите название новой категории."));
    if (list.some((c) => c.name.toLowerCase() === n.toLowerCase()))
      return setError(L(`There is already a category “${n}”.`, `Категория «${n}» уже есть.`));
    setError(null);
    if (await put([...list, { name: n, folder }])) {
      setName("");
      setFolder(null);
    }
  };
  const setAt = (i: number, p: Partial<Category>) => put(list.map((c, k) => (k === i ? { ...c, ...p } : c)));
  return (
    <div className="set-group">
      <b>{L("Categories", "Категории")}</b>
      <small className="set-note">
        {L(
          "Sort Intake downloads by kind. A category with a folder saves new downloads there.",
          "Помогают разложить загрузки Приёмной. Категория с папкой сохраняет новые загрузки туда.",
        )}
      </small>
      <ul className="set-list" aria-label={L("Categories", "Категории")}>
        {list.length === 0 && <li className="set-none">{L("No categories yet.", "Категорий пока нет.")}</li>}
        {list.map((c, i) => (
          <li key={c.name} className="set-item">
            <span className="set-item-t">
              <b>{c.name}</b>
              <small title={c.folder ?? undefined}>{c.folder ?? L("download folder", "папка загрузок")}</small>
            </span>
            <IconButton
              g={G.folder}
              label={L(`Choose a folder for ${c.name}`, `Выбрать папку для «${c.name}»`)}
              onClick={async () => {
                const f = await pickFolder(c.folder);
                if (f) setAt(i, { folder: f });
              }}
            />
            {c.folder && (
              <IconButton
                g={G.cancel}
                label={L(`Save ${c.name} to the download folder`, `Сохранять «${c.name}» в папку загрузок`)}
                onClick={() => setAt(i, { folder: null })}
              />
            )}
            <IconButton
              g={G.delete}
              label={L(`Remove category ${c.name}`, `Удалить категорию «${c.name}»`)}
              onClick={() => put(list.filter((_, k) => k !== i))}
            />
          </li>
        ))}
      </ul>
      <div className="set-add">
        <input
          className={`input${error ? " bad" : ""}`}
          value={name}
          placeholder={L("New category", "Новая категория")}
          aria-label={L("Name of the new category", "Название новой категории")}
          aria-invalid={!!error}
          aria-describedby={error ? "cat-e" : undefined}
          onChange={(e) => setName(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && add()}
        />
        <Button
          size="sm"
          icon={G.folder}
          title={folder ?? L("Optional: where its downloads go", "Необязательно: куда сохранять её загрузки")}
          onClick={async () => {
            const f = await pickFolder(folder);
            if (f) setFolder(f);
          }}
        >
          {folder ? leaf(folder) : L("Folder…", "Папка…")}
        </Button>
        {folder && <IconButton g={G.cancel} label={L("Don't use a folder of its own", "Без своей папки")} onClick={() => setFolder(null)} />}
        <Button size="sm" variant="tint" icon={G.add} onClick={add}>
          {L("Add category", "Добавить категорию")}
        </Button>
      </div>
      {error && (
        <p id="cat-e" className="field-err" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}

// ---- search ------------------------------------------------------------------------------

function Indexers() {
  const api = getApi();
  const toast = useStore((s) => s.toast);
  const [list, setList] = useState<Indexer[] | null>(null);
  const [saved, setSaved] = useState("");
  const [reveal, setReveal] = useState<number[]>([]);
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let stop = false;
    setFailed(false);
    act(L("Couldn't read the indexers", "Не удалось прочитать индексаторы"), () => api.indexers()).then((l) => {
      if (stop) return;
      // without the saved list, an empty editor could overwrite it: offer a retry instead
      if (!l) return setFailed(true);
      setList(l);
      setSaved(JSON.stringify(l));
    });
    return () => {
      stop = true;
    };
  }, [attempt]); // eslint-disable-line react-hooks/exhaustive-deps

  if (!list && failed)
    return (
      <div className="set-empty">
        <Icon g={G.warning} />
        <span className="sp">{L("Couldn't read the indexers.", "Не удалось прочитать индексаторы.")}</span>
        <Button size="sm" icon={G.refresh} onClick={() => setAttempt(attempt + 1)}>
          {L("Try again", "Повторить")}
        </Button>
      </div>
    );
  if (!list)
    return (
      <div className="g-wait">
        <Spinner small />
        {L("Reading the indexers…", "Читаем индексаторы…")}
      </div>
    );
  const dirty = JSON.stringify(list) !== saved;
  const edit = (i: number, p: Partial<Indexer>) => setList(list.map((x, k) => (k === i ? { ...x, ...p } : x)));
  const add = () => {
    setList([...list, { name: "", url: "", api_key: "", enabled: true }]);
    setTimeout(() => document.getElementById(`idx-${list.length}-n`)?.focus(), 0);
  };
  const removeAt = (i: number) => {
    setList(list.filter((_, k) => k !== i));
    setReveal([]);
    setErrors({});
  };
  const submit = async () => {
    const e: Record<string, string> = {};
    const names = new Set<string>();
    list.forEach((x, i) => {
      const n = x.name.trim().toLowerCase();
      if (!n) e[`${i}-n`] = L("Name it, for example Jackett.", "Дайте название, например Jackett.");
      else if (names.has(n)) e[`${i}-n`] = L("Another indexer has this name.", "Такое название уже есть.");
      names.add(n);
      if (!/^https?:\/\/\S+$/i.test(x.url.trim()))
        e[`${i}-u`] = L("Paste the Torznab address: it starts with http:// or https://.", "Вставьте адрес Torznab: он начинается с http:// или https://.");
    });
    setErrors(e);
    const first = Object.keys(e)[0];
    if (first) {
      document.getElementById(`idx-${first}`)?.focus();
      return;
    }
    const next = list.map((x) => ({ ...x, name: x.name.trim(), url: x.url.trim(), api_key: x.api_key.trim() }));
    setBusy(true);
    const ok = await act(L("Couldn't save the indexers", "Не удалось сохранить индексаторы"), async () => {
      await api.setIndexers(next);
      return true;
    });
    setBusy(false);
    if (!ok) return;
    setList(next);
    setSaved(JSON.stringify(next));
    toast(L("Indexers saved", "Индексаторы сохранены"), "ok");
  };
  const field = (i: number, k: "n" | "u") => ({
    id: `idx-${i}-${k}`,
    "aria-invalid": !!errors[`${i}-${k}`],
    "aria-describedby": errors[`${i}-${k}`] ? `idx-${i}-${k}-e` : undefined,
  });
  const err = (i: number, k: "n" | "u") =>
    errors[`${i}-${k}`] && (
      <p id={`idx-${i}-${k}-e`} className="field-err">
        {errors[`${i}-${k}`]}
      </p>
    );

  return (
    <>
      <p className="cs set-lead">
        {L(
          "Search asks Torznab indexers, such as Jackett or Prowlarr running on this computer. In Jackett, copy an indexer's Torznab feed address and the API key from the top of its page. Search and what you download from it use the regular internet and go to Intake, never to Air.",
          "Поиск опрашивает индексаторы Torznab — например, Jackett или Prowlarr на этом компьютере. В Jackett скопируйте адрес Torznab-ленты индексатора и API-ключ сверху его страницы. Поиск и скачанное из него идут через обычный интернет и попадают в Приёмную, не в Эфир.",
        )}
      </p>
      {list.length === 0 && (
        <div className="set-empty">
          <Icon g={G.search} />
          <span>{L("No indexers yet. Add one to search from BoltTorrent.", "Индексаторов пока нет. Добавьте, чтобы искать из BoltTorrent.")}</span>
        </div>
      )}
      {list.map((x, i) => {
        const shown = reveal.includes(i);
        return (
          <div className="idx" key={i}>
            <div className="idx-h">
              <Check
                checked={x.enabled}
                onChange={(enabled) => edit(i, { enabled })}
                label={L("Search in this indexer", "Искать в этом индексаторе")}
              />
              <span className="sp" />
              <IconButton
                g={G.delete}
                label={x.name ? L(`Remove ${x.name}`, `Удалить ${x.name}`) : L("Remove this indexer", "Удалить этот индексатор")}
                onClick={() => removeAt(i)}
              />
            </div>
            <div className="form-row">
              <div className="field idx-name">
                <label htmlFor={`idx-${i}-n`}>{L("Name", "Название")}</label>
                <input
                  {...field(i, "n")}
                  className={`input${errors[`${i}-n`] ? " bad" : ""}`}
                  value={x.name}
                  placeholder="Jackett"
                  onChange={(e) => edit(i, { name: e.target.value })}
                />
                {err(i, "n")}
              </div>
              <div className="field grow">
                <label htmlFor={`idx-${i}-u`}>{L("Torznab address", "Адрес Torznab")}</label>
                <input
                  {...field(i, "u")}
                  className={`input input-m${errors[`${i}-u`] ? " bad" : ""}`}
                  value={x.url}
                  spellCheck={false}
                  placeholder="http://127.0.0.1:9117/api/v2.0/indexers/all/results/torznab"
                  onChange={(e) => edit(i, { url: e.target.value })}
                />
                {err(i, "u")}
              </div>
            </div>
            <div className="field">
              <label htmlFor={`idx-${i}-k`}>{L("API key", "API-ключ")}</label>
              <div className="set-line">
                <input
                  id={`idx-${i}-k`}
                  className="input input-m"
                  type={shown ? "text" : "password"}
                  autoComplete="off"
                  spellCheck={false}
                  value={x.api_key}
                  placeholder={L("if the indexer asks for one", "если индексатор его просит")}
                  onChange={(e) => edit(i, { api_key: e.target.value })}
                />
                <Button
                  size="sm"
                  aria-pressed={shown}
                  aria-label={shown ? L("Hide the API key", "Скрыть API-ключ") : L("Show the API key", "Показать API-ключ")}
                  onClick={() => setReveal(shown ? reveal.filter((k) => k !== i) : [...reveal, i])}
                >
                  {shown ? L("Hide", "Скрыть") : L("Show", "Показать")}
                </Button>
              </div>
            </div>
          </div>
        );
      })}
      <div className="set-bar">
        <Button size="sm" icon={G.add} onClick={add}>
          {L("Add indexer", "Добавить индексатор")}
        </Button>
        <span className="sp" />
        {dirty && <span className="set-unsaved">{L("Unsaved changes", "Изменения не сохранены")}</span>}
        <Button size="sm" variant="primary" icon={G.save} disabled={!dirty || busy} onClick={submit}>
          {L("Save indexers", "Сохранить индексаторы")}
        </Button>
      </div>
    </>
  );
}

// ---- windows -----------------------------------------------------------------------------

function FileAssociations() {
  const api = getApi();
  const [a, setA] = useState<Associations | null>(null);
  const [failed, setFailed] = useState(false);
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let stop = false;
    setFailed(false);
    act(L("Couldn't read the file associations", "Не удалось прочитать связи с файлами"), () => api.associations()).then((x) => {
      if (stop) return;
      if (x) setA(x);
      else setFailed(true);
    });
    return () => {
      stop = true;
    };
  }, [attempt]); // eslint-disable-line react-hooks/exhaustive-deps
  if (!a && failed)
    return (
      <div className="set-empty">
        <Icon g={G.warning} />
        <span className="sp">{L("Couldn't ask Windows which files open in BoltTorrent.", "Не удалось узнать у Windows, какие файлы открывает BoltTorrent.")}</span>
        <Button size="sm" icon={G.refresh} onClick={() => setAttempt(attempt + 1)}>
          {L("Try again", "Повторить")}
        </Button>
      </div>
    );
  if (!a)
    return (
      <div className="g-wait">
        <Spinner small />
        {L("Asking Windows…", "Спрашиваем Windows…")}
      </div>
    );
  const put = async (next: Associations) => {
    const prev = a;
    setA(next);
    const ok = await act(L("Couldn't change the file associations", "Не удалось изменить связи с файлами"), async () => {
      await api.setAssociations(next);
      return true;
    });
    if (!ok) setA(prev);
  };
  return (
    <>
      <Toggle
        checked={a.torrent}
        onChange={(torrent) => put({ ...a, torrent })}
        title={L("Open .torrent files in BoltTorrent", "Открывать .torrent в BoltTorrent")}
        text={L("A double click on a .torrent file opens the add window.", "Двойной щелчок по .torrent-файлу открывает окно добавления.")}
      />
      <Toggle
        checked={a.magnet}
        onChange={(magnet) => put({ ...a, magnet })}
        title={L("Open magnet links in BoltTorrent", "Открывать magnet-ссылки в BoltTorrent")}
        text={L("A magnet link clicked in the browser opens the add window.", "Magnet-ссылка, нажатая в браузере, открывает окно добавления.")}
      />
    </>
  );
}

// ---- schedule ----------------------------------------------------------------------------

/** "HH:MM", saved when the field loses focus so stepping through hours doesn't save each step. */
function TimeField({ label, value, onSave }: { label: string; value: string; onSave: (v: string) => void }) {
  const [t, setT] = useState(value);
  useEffect(() => setT(value), [value]);
  const ok = (v: string) => /^\d\d:\d\d$/.test(v);
  return (
    <label className="sch-t">
      <span>{label}</span>
      <input
        type="time"
        className="input"
        value={t}
        onChange={(e) => setT(e.target.value)}
        onBlur={() => {
          if (!ok(t)) setT(value);
          else if (t !== value) onSave(t);
        }}
      />
    </label>
  );
}

function ScheduleSection({ app, save }: { app: AppSettings; save: (a: AppSettings) => void }) {
  const s = app.schedule;
  const put = (p: Partial<Schedule>) => save({ ...app, schedule: { ...s, ...p } });
  // the week starts on Monday in both languages; 0 is Sunday
  const week = [1, 2, 3, 4, 5, 6, 0];
  return (
    <>
      <Toggle
        checked={s.enabled}
        onChange={(enabled) => put({ enabled })}
        title={L("Other speed limits on a schedule", "Другие пределы скорости по расписанию")}
        text={L(
          "At the time below, these limits replace the ones in Speed. Quiet mode in Air still caps upload at its own value.",
          "В это время пределы ниже заменяют заданные в разделе «Скорость». Режим «Тихо» в Эфире по-прежнему ограничивает отдачу своим значением.",
        )}
      />
      <div className={s.enabled ? undefined : "set-dim"}>
        <div className="set-row">
          <div>
            <b id="sch-time">{L("Time", "Время")}</b>
            <small>
              {s.from > s.to
                ? L(`Overnight: from ${s.from} until ${s.to} the next day.`, `Через полночь: с ${s.from} до ${s.to} следующего дня.`)
                : L("If it ends earlier than it starts, it runs overnight.", "Если конец раньше начала, время идёт через полночь.")}
            </small>
          </div>
          <div className="sch-time" role="group" aria-labelledby="sch-time">
            <TimeField label={L("from", "с")} value={s.from} onSave={(from) => put({ from })} />
            <TimeField label={L("to", "до")} value={s.to} onSave={(to) => put({ to })} />
          </div>
        </div>
        <div className="set-row">
          <div>
            <b id="sch-days">{L("Days", "Дни")}</b>
            <small className={s.days.length ? undefined : "set-err"}>
              {s.days.length
                ? L("The time starts on the days you choose.", "Время начинается в выбранные дни.")
                : L("Choose at least one day, or the schedule never starts.", "Выберите хотя бы один день, иначе расписание не включится.")}
            </small>
          </div>
          <div className="sch-days" role="group" aria-labelledby="sch-days">
            {week.map((d) => {
              const on = s.days.includes(d);
              return (
                <button
                  key={d}
                  type="button"
                  className={`chip${on ? " on" : ""}`}
                  aria-pressed={on}
                  onClick={() => put({ days: on ? s.days.filter((x) => x !== d) : [...s.days, d].sort((a, b) => a - b) })}
                >
                  {weekdayShort(d)}
                </button>
              );
            })}
          </div>
        </div>
        <Limit
          label={L("Upload at that time", "Отдача в это время")}
          hint={L("Empty means no limit.", "Пусто — без предела.")}
          value={s.up_kib}
          onSave={(up_kib) => put({ up_kib })}
        />
        <Limit
          label={L("Download at that time", "Загрузка в это время")}
          hint={L("Empty means no limit.", "Пусто — без предела.")}
          value={s.down_kib}
          onSave={(down_kib) => put({ down_kib })}
        />
      </div>
    </>
  );
}

// ---- checks of typed values --------------------------------------------------------------

const listCheck = (t: string) =>
  /^https?:\/\/\S+$/i.test(t) || /^([a-z]:[\\/]|\\\\|\/)/i.test(t)
    ? null
    : L(
        "Enter an http(s):// address or the full path to a file, such as C:\\Lists\\blocklist.p2p.",
        "Нужен адрес http(s):// или полный путь к файлу, например C:\\Lists\\blocklist.p2p.",
      );

const proxyCheck = (t: string) => {
  const m = /^socks5h?:\/\/(?:[^\s@/]+@)?(\[[0-9a-f:.]+\]|[^\s:@/[\]]+):(\d{1,5})\/?$/i.exec(t);
  return m && Number(m[2]) >= 1 && Number(m[2]) <= 65535
    ? null
    : L(
        "Write it as socks5://host:port or socks5h://host:port, with user:password@ before the host if the proxy asks for a login.",
        "Формат: socks5://хост:порт или socks5h://хост:порт; если прокси просит вход — логин:пароль@ перед хостом.",
      );
};

export function Settings() {
  const api = getApi();
  const open = useStore((s) => s.settingsOpen);
  const openSettings = useStore((s) => s.openSettings);
  const openLogs = useStore((s) => s.openLogs);
  const app = useStore((s) => s.app);
  const setApp = useStore((s) => s.setApp);
  const settings = useStore((s) => s.snap?.settings);
  const link = useStore((s) => s.snap?.link);
  const intakeLink = useStore((s) => s.snap?.intake_link);
  const stored = useSection((s) => s.section);
  const section: Section = stored ?? (api.demo ? hashSection() : null) ?? "general";
  const setSection = (next: Section) => useSection.setState({ section: next });
  const [port, setPort] = useState("");
  useEffect(() => setPort(app ? String(app.api_port) : ""), [app]);
  const [airPort, setAirPort] = useState("");
  const [adapters, setAdapters] = useState<AdapterInfo[] | null>(null);
  const reach = useStore((s) => s.snap?.air_reach);
  useEffect(() => {
    if (!open || section !== "network") return;
    api.adapters().then(setAdapters, () => setAdapters([]));
  }, [open, section]); // eslint-disable-line react-hooks/exhaustive-deps
  if (!app || !settings) return null;
  // Air has been up a while and no peer has connected in: they can't reach it
  const upFor = reach?.up_since_unix ? Date.now() / 1000 - reach.up_since_unix : 0;
  const reachBad = !!reach && link?.state === "up" && reach.incoming === 0 && upFor > 600;
  const reachText =
    link?.state !== "up"
      ? L("Air isn't running: the adapter is not there.", "Эфир не работает: адаптера нет.")
      : !reach || upFor <= 600
        ? L("Checking: Air started less than 10 minutes ago.", "Проверяем: Эфир запущен меньше 10 минут назад.")
        : reach.incoming > 0
          ? L(`Yes: ${reach.incoming} incoming connections since Air started.`, `Да: ${reach.incoming} входящих подключений с запуска Эфира.`)
          : reach.private_address
            ? L(
                "No one has connected in. The adapter has a private address and nothing forwards a port to it, so peers can't reach you; you can only reach peers whose port is open. Seeding to a tracker needs a VPN that forwards a port to this computer.",
                "Входящих подключений не было. У адаптера частный адрес, и порт на него никто не пробрасывает: пиры до вас не достучатся, а вы — только до тех, у кого порт открыт. Для раздачи на трекере нужен VPN с пробросом порта на этот компьютер.",
              )
            : L(
                "No one has connected in yet. Check that the port is open on the VPN's side.",
                "Входящих подключений пока не было. Проверьте, открыт ли порт на стороне VPN.",
              );
  const windowsDefault = adapters?.find((a) => a.default_route);
  const intakeOnVpn = !settings.intake_adapter && !!windowsDefault?.vpn;
  const intakeAdapterText = settings.intake_adapter
    ? L(`Intake leaves through ${settings.intake_adapter} only.`, `Приёмная выходит только через ${settings.intake_adapter}.`)
    : windowsDefault
      ? windowsDefault.vpn
        ? L(
            `Windows sends traffic through ${windowsDefault.name}, a VPN, so Intake goes through it too. Pick your Wi-Fi or Ethernet to keep downloads off the VPN.`,
            `Windows отправляет трафик через ${windowsDefault.name} — это VPN, значит, и Приёмная идёт через него. Выберите Wi-Fi или Ethernet, чтобы загрузки шли мимо VPN.`,
          )
        : L(`Windows sends Intake through ${windowsDefault.name}.`, `Windows отправляет Приёмную через ${windowsDefault.name}.`)
      : L("Intake follows Windows routing.", "Приёмная идёт так, как решит Windows.");
  const save = (next: AppSettings) => {
    setApp(next);
    act(L("Couldn't save the settings", "Не удалось сохранить настройки"), () => api.setAppSettings(next));
  };

  let body: React.ReactNode = null;
  if (section === "general")
    body = (
      <>
        <div className="set-row">
          <div>
            <b>{L("Theme", "Тема")}</b>
          </div>
          <Segmented<ThemePref>
            label={L("Theme", "Тема")}
            value={app.theme}
            onChange={(theme) => save({ ...app, theme })}
            options={[
              { value: "system", label: L("Match Windows", "Как в Windows") },
              { value: "dark", label: L("Dark", "Тёмная") },
              { value: "light", label: L("Light", "Светлая") },
            ]}
          />
        </div>
        <div className="set-row">
          <div>
            <b>{L("Language", "Язык")}</b>
          </div>
          <Segmented<Lang>
            label={L("Language", "Язык")}
            value={lang()}
            onChange={(next) => {
              if (next === lang()) return;
              setLang(next);
              location.reload();
            }}
            options={[
              { value: "en", label: "English" },
              // each language is named in itself, so it reads the same in both
              { value: "ru", label: "Русский" },
            ]}
          />
        </div>
        <div className="set-row">
          <div>
            <b>{L("Download folder", "Папка загрузок")}</b>
            <small>{app.download_dir}</small>
          </div>
          <Button
            size="sm"
            icon={G.folder}
            onClick={async () => {
              const f = await pickFolder(app.download_dir);
              if (f) save({ ...app, download_dir: f });
            }}
          >
            {L("Change…", "Изменить…")}
          </Button>
        </div>
        <div className="set-row">
          <div>
            <b>{L("BoltTorrent data", "Данные BoltTorrent")}</b>
            <small>
              {app.data_dir}
              {L(
                " — the list, event log, daily history, copies of .torrent files",
                " — список, журнал событий, история по дням, копии .torrent",
              )}
            </small>
          </div>
          <IconButton
            g={G.folder}
            label={L("Open data folder", "Открыть папку данных")}
            onClick={() => act(L("Couldn't open the folder", "Не удалось открыть папку"), () => api.reveal(app.data_dir))}
          />
        </div>
      </>
    );
  if (section === "windows")
    body = (
      <>
        <Toggle
          checked={app.tray}
          onChange={(tray) => save({ ...app, tray })}
          title={L("Close to the tray", "Закрывать в трей")}
          text={L(
            "The close button hides the window and BoltTorrent keeps seeding and downloading. Quit from the tray icon's menu.",
            "Кнопка закрытия прячет окно, а BoltTorrent продолжает раздавать и качать. Выйти — через меню значка в трее.",
          )}
        />
        <Toggle
          checked={app.start_with_windows}
          onChange={(start_with_windows) => save({ ...app, start_with_windows })}
          title={L("Start with Windows", "Запускать вместе с Windows")}
          text={L("Air goes back to seeding as soon as the adapter is up.", "Эфир вернётся к раздаче, как только появится адаптер.")}
        />
        <Toggle
          checked={app.start_minimized}
          onChange={(start_minimized) => save({ ...app, start_minimized })}
          title={L("Start minimized", "Запускать свёрнутым")}
          text={
            app.tray
              ? L("Only the tray icon shows; click it to open the window.", "Виден только значок в трее; щелчок по нему открывает окно.")
              : L("The window starts minimized to the taskbar.", "Окно открывается свёрнутым на панель задач.")
          }
        />
        <Toggle
          checked={app.notify_adapter}
          onChange={(notify_adapter) => save({ ...app, notify_adapter })}
          title={L("Notify when Air stops", "Сообщать, когда Эфир встал")}
          text={L(
            "A Windows notification when the adapter disappears and Air stops seeding.",
            "Уведомление Windows, когда адаптер пропал и Эфир перестал раздавать.",
          )}
        />
        <Toggle
          checked={app.notify_done}
          onChange={(notify_done) => save({ ...app, notify_done })}
          title={L("Notify when a download finishes", "Сообщать о готовой загрузке")}
          text={L("A Windows notification for each finished Intake download.", "Уведомление Windows о каждой готовой загрузке Приёмной.")}
        />
        <TextSetting
          label={L("Run a program when a download finishes", "Запускать программу после загрузки")}
          value={app.run_on_done}
          placeholder={'"C:\\Tools\\done.cmd" "%N" "%F"'}
          hint={L(
            "%N is the torrent's name, %F its folder, %H its info hash. Put quotes around each, since names have spaces. Empty means off.",
            "%N — название раздачи, %F — её папка, %H — инфо-хеш. Берите каждый в кавычки: в названиях бывают пробелы. Пусто — выключено.",
          )}
          onSave={(run_on_done) => save({ ...app, run_on_done })}
        />
        <div className="set-sub">{L("File associations", "Связь с файлами")}</div>
        <FileAssociations />
      </>
    );
  if (section === "speed")
    body = (
      <>
        <Limit
          label={L("Upload in Full mode", "Отдача в режиме «Полная»")}
          hint={L(
            "Empty means no limit. Quiet mode in Air always caps upload at its own value.",
            "Пусто — без предела. Режим «Тихо» в Эфире всегда ограничивает отдачу своим значением.",
          )}
          value={settings.upload_limit_kib}
          onSave={(v) => act(L("Couldn't change the upload limit", "Не удалось сменить предел отдачи"), () => api.setLimits(v, settings.download_limit_kib))}
        />
        <Limit
          label={L("Download", "Загрузка")}
          hint={L(
            "Empty means no limit. Applies to all Intake downloads together.",
            "Пусто — без предела. Действует на все загрузки Приёмной сразу.",
          )}
          value={settings.download_limit_kib}
          onSave={(v) => act(L("Couldn't change the download limit", "Не удалось сменить предел загрузки"), () => api.setLimits(settings.upload_limit_kib, v))}
        />
        <div className="set-row">
          <div>
            <b>{L("Quiet mode", "Режим «Тихо»")}</b>
            <small>
              {L(
                `Upload at most ${speed(settings.quiet_upload_bps)}. Set it with quiet_upload_kib in config.toml.`,
                `Отдача не больше ${speed(settings.quiet_upload_bps)}. Значение — quiet_upload_kib в config.toml.`,
              )}
            </small>
          </div>
        </div>
        <div className="set-row">
          <div>
            <b>{L("Speed limits on a schedule", "Пределы по расписанию")}</b>
            <small>
              {app.schedule.enabled
                ? L(`On: other limits from ${app.schedule.from} to ${app.schedule.to}.`, `Включены: другие пределы с ${app.schedule.from} до ${app.schedule.to}.`)
                : L("Off.", "Выключены.")}
            </small>
          </div>
          <Button size="sm" icon={G.clock} onClick={() => setSection("schedule")}>
            {L("Set up…", "Настроить…")}
          </Button>
        </div>
      </>
    );
  if (section === "schedule") body = <ScheduleSection app={app} save={save} />;
  if (section === "connections")
    body = (
      <>
        <NumberSetting
          label={L("Peers at once, all torrents", "Пиров одновременно на все раздачи")}
          hint={L("Connections to peers across every torrent. Empty means no limit.", "Соединений с пирами на все раздачи вместе. Пусто — без предела.")}
          value={settings.peer_limit_global}
          min={1}
          max={100_000}
          empty={L("no limit", "без предела")}
          bad={L(`Enter a whole number from 1 to ${fmt(100_000)}, or leave it empty for no limit.`, `Целое число от 1 до ${fmt(100_000)}, или пусто — без предела.`)}
          onSave={(peerLimitGlobal) => saveEngine(L("Couldn't change the peer limit", "Не удалось сменить предел пиров"), { peerLimitGlobal })}
        />
        <NumberSetting
          label={L("Peers per torrent", "Пиров на раздачу")}
          hint={L(
            "For torrents without a limit of their own; set one in a torrent's details. Empty means no limit.",
            "Для раздач без своего предела — его задают в подробностях раздачи. Пусто — без предела.",
          )}
          value={settings.peer_limit_default}
          min={1}
          max={100_000}
          empty={L("no limit", "без предела")}
          bad={L(`Enter a whole number from 1 to ${fmt(100_000)}, or leave it empty for no limit.`, `Целое число от 1 до ${fmt(100_000)}, или пусто — без предела.`)}
          onSave={(peerLimitDefault) => saveEngine(L("Couldn't change the peer limit", "Не удалось сменить предел пиров"), { peerLimitDefault })}
        />
        <div className="set-sub">{L("Intake · seeding after download", "Приёмная · раздача после загрузки")}</div>
        <NumberSetting
          label={L("Seeding at once", "Раздаются одновременно")}
          hint={L(
            "Finished Intake downloads that seed at the same time; the rest wait their turn. Air always seeds everything. Empty means no limit.",
            "Сколько готовых загрузок Приёмной раздаются одновременно, остальные ждут очереди. Эфир раздаёт всё. Пусто — без предела.",
          )}
          value={settings.max_active_seeds}
          min={1}
          max={10_000}
          empty={L("no limit", "без предела")}
          bad={L(`Enter a whole number from 1 to ${fmt(10_000)}, or leave it empty for no limit.`, `Целое число от 1 до ${fmt(10_000)}, или пусто — без предела.`)}
          onSave={(maxActiveSeeds) => saveEngine(L("Couldn't change how many seed at once", "Не удалось сменить число раздач"), { maxActiveSeeds })}
        />
        <NumberSetting
          label={L("Stop seeding after", "Остановить раздачу через")}
          hint={L(
            "Minutes of seeding, or the ratio limit, whichever comes first. A torrent's own limit wins. Empty means off.",
            "Минут раздачи или предел рейтинга — что наступит раньше. Свой предел раздачи важнее. Пусто — выключено.",
          )}
          value={settings.default_seed_time_mins}
          unit={L("min", "мин")}
          min={1}
          max={525_600}
          empty={L("off", "выключено")}
          bad={L(`Enter whole minutes from 1 to ${fmt(525_600)} (a year), or leave it empty.`, `Целое число минут от 1 до ${fmt(525_600)} (год), или пусто.`)}
          onSave={(defaultSeedTimeMins) => saveEngine(L("Couldn't change the seed time limit", "Не удалось сменить предел времени раздачи"), { defaultSeedTimeMins })}
        />
      </>
    );
  // the same four switches as the engine keeps them, with one changed
  const encModes = (): { value: Encryption; label: string }[] => [
    { value: "prefer", label: L("Prefer encrypted", "Лучше с шифрованием") },
    { value: "require", label: L("Encrypted only", "Только с шифрованием") },
    { value: "allow", label: L("Plain first, encrypted if asked", "Сначала без шифрования") },
    { value: "off", label: L("Off", "Выключено") },
  ];
  const encHint = L(
    "Peer protocol encryption (MSE), as in qBittorrent and uTorrent. Encrypted only refuses peers without it. The session restarts.",
    "Шифрование протокола пиров (MSE), как в qBittorrent и uTorrent. «Только с шифрованием» отказывает пирам без него. Сессия перезапустится.",
  );
  const airNet = (p: Partial<NetworkSettings>): NetworkSettings => ({ dht: settings.dht, utp: settings.utp, lsd: false, upnp: false, ...p });
  const intakeNet = (p: Partial<NetworkSettings>): NetworkSettings => ({
    dht: settings.intake_dht,
    utp: settings.intake_utp,
    lsd: settings.intake_lsd,
    upnp: settings.intake_upnp,
    ...p,
  });
  const intakeSwitch = (on: boolean, p: Partial<NetworkSettings>, title: string, text: string) => (
    <div className="set-row">
      <Check
        checked={on}
        onChange={() => act(L("Couldn't change the download network", "Не удалось изменить сеть загрузок"), () => api.setNetwork("intake", intakeNet(p)))}
        label={
          <span className="set-check">
            <b>{title}</b>
            <small>{text}</small>
          </span>
        }
      />
    </div>
  );
  if (section === "network")
    body = (
      <>
        <div className="set-sub">{L("Air · only through the adapter", "Эфир · только через адаптер")}</div>
        <div className="set-row">
          <div>
            <b>{L("Adapter", "Адаптер")}</b>
            <small>
              {link?.state === "up"
                ? `${link.adapter} · ${link.address}${link.listen_port ? L(" · port ", " · порт ") + link.listen_port : ""}`
                : L("not found right now", "сейчас не найден")}
              {L(
                ". Adapter name, Air's port, DNS and connection timeouts are set in config.toml and apply after a restart.",
                ". Имя адаптера, порт Эфира, DNS и таймауты соединений — в config.toml, действуют после перезапуска.",
              )}
            </small>
          </div>
          <Button
            size="sm"
            icon={G.document}
            onClick={() => act(L("Couldn't open config.toml", "Не удалось открыть config.toml"), () => api.reveal(app.config_path))}
          >
            config.toml
          </Button>
        </div>
        <div className="set-row">
          <Check
            checked={settings.dht}
            onChange={(v) => act(L("Couldn't switch DHT on or off", "Не удалось переключить DHT"), () => api.setNetwork("air", airNet({ dht: v })))}
            label={
              <span className="set-check">
                <b>{L("DHT through the adapter", "DHT через адаптер")}</b>
                <small>
                  {L(
                    "Finds peers without a tracker. Private trackers don't use it. Air's session restarts.",
                    "Находит пиров без трекера. Закрытые трекеры его не используют. Сессия Эфира перезапустится.",
                  )}
                </small>
              </span>
            }
          />
        </div>
        <div className="set-row">
          <Check
            checked={settings.utp}
            onChange={(v) => act(L("Couldn't switch uTP on or off", "Не удалось переключить uTP"), () => api.setNetwork("air", airNet({ utp: v })))}
            label={
              <span className="set-check">
                <b>{L("uTP through the adapter", "uTP через адаптер")}</b>
                <small>
                  {L(
                    "Peer connections over UDP in addition to TCP. Air's session restarts.",
                    "Соединения с пирами по UDP в дополнение к TCP. Сессия Эфира перезапустится.",
                  )}
                </small>
              </span>
            }
          />
        </div>
        <div className="set-row">
          <div>
            <b>{L("Encryption", "Шифрование")}</b>
            <small>{encHint}</small>
          </div>
          <select
            className="select"
            aria-label={L("Encryption for Air", "Шифрование: Эфир")}
            value={settings.air_encryption}
            onChange={(e) =>
              act(L("Couldn't change encryption", "Не удалось сменить шифрование"), () => api.setEncryption("air", e.target.value as Encryption))
            }
          >
            {encModes().map((m) => (
              <option key={m.value} value={m.value}>
                {m.label}
              </option>
            ))}
          </select>
        </div>
        <div className="set-row">
          <div>
            <b>{L("Port for incoming peers", "Порт для входящих")}</b>
            <small>
              {settings.air_port
                ? L(
                    `${settings.air_port}, kept across restarts. A VPN that forwards a port to you must forward this one (or set listen_port in config.toml).`,
                    `${settings.air_port}, не меняется при перезапуске. VPN с пробросом порта должен пробрасывать именно его (или задайте listen_port в config.toml).`,
                  )
                : L("Chosen when Air starts, then kept.", "Выбирается при старте Эфира и дальше не меняется.")}
            </small>
          </div>
          <div className="set-inline">
            <input
              className="input set-port"
              inputMode="numeric"
              aria-label={L("Air's port", "Порт Эфира")}
              value={airPort}
              placeholder={settings.air_port ? String(settings.air_port) : "51413"}
              onChange={(e) => setAirPort(e.target.value)}
            />
            <Button
              size="sm"
              disabled={!airPort.trim()}
              onClick={() =>
                act(L("Couldn't change the port", "Не удалось сменить порт"), () => api.setPorts(Number(airPort), settings.intake_port)).then(() => setAirPort(""))
              }
            >
              {L("Set", "Задать")}
            </Button>
          </div>
        </div>
        <div className="set-row">
          <div>
            <b>{L("Can peers reach Air?", "Достучатся ли пиры до Эфира")}</b>
            <small className={reachBad ? "st-amber" : undefined}>{reachText}</small>
          </div>
        </div>
        <p className="cs">
          {L(
            "Air never uses the local network: peer discovery there (LSD) and router port forwarding (UPnP) would not go through the adapter.",
            "Эфир не пользуется локальной сетью: поиск пиров в ней (LSD) и проброс порта на роутере (UPnP) не пошли бы через адаптер.",
          )}
        </p>

        <div className="set-sub">{L("Intake · regular internet", "Приёмная · обычный интернет")}</div>
        <div className="set-row">
          <div>
            <b>{L("Download session", "Сессия загрузок")}</b>
            <small>
              {intakeLink?.state === "up"
                ? L(
                    `Running${intakeLink.listen_port ? `, port ${intakeLink.listen_port}` : ""}. Not the VPN: downloads keep going when the adapter is gone.`,
                    `Работает${intakeLink.listen_port ? `, порт ${intakeLink.listen_port}` : ""}. Не через VPN: без адаптера загрузки не останавливаются.`,
                  )
                : intakeLink?.state === "error"
                  ? L(`Stopped: ${intakeLink.reason}`, `Остановлена: ${intakeLink.reason}`)
                  : L("Starting…", "Запускается…")}
              {L(" The port is intake_listen_port in config.toml.", " Порт — intake_listen_port в config.toml.")}
            </small>
          </div>
        </div>
        <div className="set-row">
          <div>
            <b>{L("Network adapter", "Сетевой адаптер")}</b>
            <small className={intakeOnVpn ? "st-amber" : undefined}>{intakeAdapterText}</small>
          </div>
          <select
            className="select set-adapter"
            aria-label={L("Intake's network adapter", "Сетевой адаптер Приёмной")}
            value={settings.intake_adapter ?? ""}
            onChange={(e) =>
              act(L("Couldn't change Intake's adapter", "Не удалось сменить адаптер Приёмной"), () =>
                api.setIntakeAdapter(e.target.value || null),
              )
            }
          >
            <option value="">{L("Follow Windows", "Как решит Windows")}</option>
            {(adapters ?? [])
              .filter((a) => a.name !== app.interface)
              .map((a) => (
                <option key={a.name} value={a.name} disabled={!a.up || !a.ipv4}>
                  {a.name}
                  {a.ipv4 ? ` · ${a.ipv4}` : L(" · not connected", " · не подключён")}
                  {a.vpn ? L(" · VPN", " · VPN") : ""}
                </option>
              ))}
          </select>
        </div>
        {intakeSwitch(
          settings.intake_dht,
          { dht: !settings.intake_dht },
          L("DHT and peer exchange", "DHT и обмен пирами"),
          L("More peers, and magnet links work without a tracker.", "Больше пиров, magnet-ссылки работают без трекера."),
        )}
        {intakeSwitch(
          settings.intake_upnp,
          { upnp: !settings.intake_upnp },
          L("UPnP port forwarding", "UPnP-проброс порта"),
          L("Asks your router to open the port, so more peers can connect to you.", "Просит роутер открыть порт, чтобы к вам подключалось больше пиров."),
        )}
        {intakeSwitch(
          settings.intake_lsd,
          { lsd: !settings.intake_lsd },
          L("Peers on your home network (LSD)", "Пиры в домашней сети (LSD)"),
          L("Finds computers on your local network that have the same torrent.", "Находит компьютеры в вашей сети с той же раздачей."),
        )}
        {intakeSwitch(
          settings.intake_utp,
          { utp: !settings.intake_utp },
          L("uTP", "uTP"),
          L("Peer connections over UDP in addition to TCP.", "Соединения с пирами по UDP в дополнение к TCP."),
        )}
        <div className="set-row">
          <div>
            <b>{L("Encryption", "Шифрование")}</b>
            <small>{encHint}</small>
          </div>
          <select
            className="select"
            aria-label={L("Encryption for Intake", "Шифрование: Приёмная")}
            value={settings.intake_encryption}
            onChange={(e) =>
              act(L("Couldn't change encryption", "Не удалось сменить шифрование"), () => api.setEncryption("intake", e.target.value as Encryption))
            }
          >
            {encModes().map((m) => (
              <option key={m.value} value={m.value}>
                {m.label}
              </option>
            ))}
          </select>
        </div>
        <p className="cs">
          {L(
            "Each switch restarts the download session; downloads pick up where they were.",
            "Каждый переключатель перезапускает сессию загрузок; загрузки продолжатся с того же места.",
          )}
        </p>
      </>
    );
  if (section === "privacy") {
    const n = settings.blocklist_count;
    body = (
      <>
        <div className="set-sub">{L("IP blocklist", "Чёрный список IP")}</div>
        <TextSetting
          label={L("List of IP ranges", "Список диапазонов IP")}
          value={settings.blocklist}
          placeholder={L("https://… or C:\\Lists\\blocklist.p2p", "https://… или C:\\Lists\\blocklist.p2p")}
          check={listCheck}
          hint={
            !settings.blocklist
              ? L(
                  "An address or a file of IP ranges. BoltTorrent doesn't connect to peers in them. Empty means off.",
                  "Адрес или файл с диапазонами IP. BoltTorrent не соединяется с пирами из них. Пусто — выключено.",
                )
              : n > 0
                ? L(
                    `${fmt(n)} ${plural(n, ["range", "ranges"], ["диапазон", "диапазона", "диапазонов"])} loaded. BoltTorrent doesn't connect to peers in them.`,
                    `Загружено: ${fmt(n)} ${plural(n, ["range", "ranges"], ["диапазон", "диапазона", "диапазонов"])}. BoltTorrent не соединяется с пирами из них.`,
                  )
                : L(
                    "No ranges loaded from it yet. If this stays, check that the address opens or the file exists.",
                    "Из него пока ничего не загружено. Если так и останется, проверьте, что адрес открывается или файл на месте.",
                  )
          }
          onSave={(blocklist) => saveEngine(L("Couldn't change the blocklist", "Не удалось сменить чёрный список"), { blocklist })}
        >
          <Button
            size="sm"
            icon={G.document}
            onClick={async () => {
              const f = await act(L("Couldn't open the file picker", "Не удалось открыть выбор файла"), () => api.pickFile(null));
              if (f) saveEngine(L("Couldn't change the blocklist", "Не удалось сменить чёрный список"), { blocklist: f });
            }}
          >
            {L("File…", "Файл…")}
          </Button>
        </TextSetting>

        <div className="set-sub">{L("Banned peers", "Заблокированные пиры")}</div>
        {settings.banned.length === 0 ? (
          <p className="cs set-lead">
            {L(
              "No one is banned. To ban a peer, open a torrent's details, Peers tab.",
              "Заблокированных нет. Заблокировать пира можно в подробностях раздачи, вкладка «Пиры».",
            )}
          </p>
        ) : (
          <ul className="set-list" aria-label={L("Banned peers", "Заблокированные пиры")}>
            {settings.banned.map((ip) => (
              <li key={ip} className="set-item">
                <span className="set-item-t mono">{ip}</span>
                <Button
                  size="sm"
                  aria-label={L(`Unban ${ip}`, `Разблокировать ${ip}`)}
                  onClick={() => act(L(`Couldn't unban ${ip}`, `Не удалось разблокировать ${ip}`), () => api.unbanPeer(ip))}
                >
                  {L("Unban", "Разблокировать")}
                </Button>
              </li>
            ))}
          </ul>
        )}

        <div className="set-sub">{L("Proxy · Intake only", "Прокси · только Приёмная")}</div>
        <TextSetting
          label={L("SOCKS5 proxy", "Прокси SOCKS5")}
          value={settings.intake_proxy}
          placeholder="socks5h://127.0.0.1:1080"
          check={proxyCheck}
          hint={L(
            "Intake's peers and http trackers go through it; socks5h:// also resolves names on the proxy. While it is set, DHT, LSD, UPnP, uTP and UDP trackers are off for Intake. Never applies to Air: Air goes only through the adapter. Empty means off.",
            "Пиры и http-трекеры Приёмной идут через него; socks5h:// ещё и разрешает имена на прокси. Пока он задан, DHT, LSD, UPnP, uTP и UDP-трекеры у Приёмной выключены. К Эфиру не относится: Эфир ходит только через адаптер. Пусто — выключено.",
          )}
          onSave={(intakeProxy) => saveEngine(L("Couldn't change the proxy", "Не удалось сменить прокси"), { intakeProxy })}
        />
      </>
    );
  }
  if (section === "folders")
    body = (
      <>
        <div className="set-sub">{L("Watch folders", "Папки слежения")}</div>
        <WatchFolders app={app} save={save} />
        <div className="set-sub">{L("Intake · finished downloads", "Приёмная · готовые загрузки")}</div>
        <div className="set-row">
          <div>
            <b>{L("Move finished downloads to", "Переносить готовые загрузки в")}</b>
            <small>
              {settings.move_completed_to ??
                L(
                  "Off: files stay where they were downloaded. Air's files are never moved.",
                  "Выключено: файлы остаются там, куда скачались. Файлы Эфира не переносятся никогда.",
                )}
            </small>
          </div>
          <div className="set-acts">
            <Button
              size="sm"
              icon={G.folder}
              onClick={async () => {
                const f = await pickFolder(settings.move_completed_to);
                if (f) saveEngine(L("Couldn't change where finished downloads go", "Не удалось сменить папку готовых загрузок"), { moveCompletedTo: f });
              }}
            >
              {L("Choose…", "Выбрать…")}
            </Button>
            {settings.move_completed_to && (
              <IconButton
                g={G.cancel}
                label={L("Don't move finished downloads", "Не переносить готовые загрузки")}
                onClick={() => saveEngine(L("Couldn't change where finished downloads go", "Не удалось сменить папку готовых загрузок"), { moveCompletedTo: null })}
              />
            )}
          </div>
        </div>
        <Categories list={settings.categories} />
      </>
    );
  if (section === "search") body = <Indexers />;
  if (section === "access")
    body = (
      <>
        <div className="set-row">
          <Check
            checked={app.api_enabled}
            onChange={(api_enabled) => save({ ...app, api_enabled })}
            label={
              <span className="set-check">
                <b>{L("Local HTTP API", "Локальный HTTP API")}</b>
                <small>
                  {L(
                    "Like rqbit's: the list and stats, adding, pausing, stream links and a playlist for VLC, metrics for Prometheus. Only on 127.0.0.1 — other computers can't reach it.",
                    "Как у rqbit: список и статистика, добавление, пауза, потоковые ссылки и плейлист для VLC, метрики для Prometheus. Только на 127.0.0.1 — с других компьютеров недоступен.",
                  )}
                </small>
              </span>
            }
          />
        </div>
        <div className="set-row">
          <div>
            <label htmlFor="api-port">
              <b>{L("Port", "Порт")}</b>
            </label>
            <small>
              {app.api_enabled
                ? L(`Address: http://127.0.0.1:${app.api_port}/`, `Адрес: http://127.0.0.1:${app.api_port}/`)
                : L("Turn on the API to get an address.", "Включите API, чтобы открыть адрес.")}
            </small>
          </div>
          <input
            id="api-port"
            className="input input-s"
            inputMode="numeric"
            value={port}
            onChange={(e) => setPort(e.target.value)}
            onBlur={() => {
              const n = Number(port);
              if (Number.isInteger(n) && n >= 1024 && n <= 65535) save({ ...app, api_port: n });
              else setPort(String(app.api_port));
            }}
          />
        </div>
      </>
    );
  if (section === "logs")
    body = (
      <>
        <div className="set-row">
          <div>
            <label htmlFor="log-level">
              <b>{L("Log detail", "Подробность журнала")}</b>
            </label>
            <small>
              {L(
                "A detailed log helps sort out a problem with a tracker or a peer, but grows fast.",
                "Подробный журнал помогает разобраться с трекером или пиром, но быстро растёт.",
              )}
            </small>
          </div>
          <select
            id="log-level"
            className="select"
            value={app.log_level}
            onChange={(e) => {
              const log_level = e.target.value;
              save({ ...app, log_level });
            }}
          >
            <option value="error">{L("errors only", "только ошибки")}</option>
            <option value="warn">{L("errors and warnings", "ошибки и предупреждения")}</option>
            <option value="info">{L("normal", "обычный")}</option>
            <option value="debug">{L("detailed", "подробный")}</option>
            <option value="trace">{L("everything", "всё подряд")}</option>
          </select>
        </div>
        <div className="set-row">
          <div>
            <b>{L("App log", "Журнал программы")}</b>
            <small>{L("A live stream of engine messages, like “Logs” in rqbit.", "Живой поток сообщений движка, как «Logs» в rqbit.")}</small>
          </div>
          <Button
            size="sm"
            icon={G.logs}
            onClick={() => {
              openSettings(false);
              openLogs(true);
            }}
          >
            {L("Open log", "Открыть журнал")}
          </Button>
        </div>
      </>
    );
  if (section === "keys")
    body = (
      <dl className="keys">
        <dt>Ctrl+1 / Ctrl+2</dt>
        <dd>{L("Air / Intake", "Эфир / Приёмная")}</dd>
        <dt>Ctrl+O, Ctrl+V</dt>
        <dd>{L("add a .torrent, paste a magnet or http link", "добавить .torrent, вставить magnet- или http-ссылку")}</dd>
        <dt>↑ ↓, Enter</dt>
        <dd>{L("select, details", "выбор, подробнее")}</dd>
        <dt>Shift+↑ ↓, Ctrl+A</dt>
        <dd>{L("select several, select all", "выбрать несколько, выбрать все")}</dd>
        <dt>{L("Space, Del", "Пробел, Del")}</dt>
        <dd>{L("pause, remove", "пауза, убрать")}</dd>
        <dt>Alt+↑ ↓</dt>
        <dd>{L("queue order", "порядок очереди")}</dd>
        <dt>Ctrl+F, Esc</dt>
        <dd>{L("search, close", "поиск, закрыть")}</dd>
        <dt>Ctrl+L</dt>
        <dd>{L("app log", "журнал программы")}</dd>
        <dt>{L("Tab to the chart, ← →, Shift", "Tab на график, ← →, Shift")}</dt>
        <dd>{L("time on the chart, select a range", "время на графике, выделить промежуток")}</dd>
      </dl>
    );

  return (
    <Dialog open={open} onClose={() => openSettings(false)} title={L("Settings", "Настройки")} width={780}>
      <div className="set2">
        <nav className="set-nav" aria-label={L("Settings sections", "Разделы настроек")}>
          {sections().map((s) => (
            <button
              key={s.key}
              type="button"
              className={section === s.key ? "on" : ""}
              aria-current={section === s.key ? "page" : undefined}
              onClick={() => setSection(s.key)}
            >
              {s.label}
            </button>
          ))}
        </nav>
        <div className="set">{body}</div>
      </div>
    </Dialog>
  );
}
