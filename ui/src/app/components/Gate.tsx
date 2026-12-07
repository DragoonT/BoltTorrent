import { useEffect, useMemo, useRef, useState } from "react";
import type { Kind, Preview, Source } from "../api/types";
import { bytes } from "../format";
import { count, L } from "../i18n";
import { act, errorText, getApi, NO_CATEGORIES, useStore } from "../store";
import { Dialog } from "./Dialog";
import { FileTree, type TreeFile } from "./FileTree";
import { Button, Check, G, Icon, Spinner } from "./ui";

const sourceKey = (s: Source) => ("magnet" in s ? s.magnet : "url" in s ? s.url : s.file);
const isMagnet = (s: string) => /^magnet:\?/i.test(s.trim());
const isLink = (s: string) => /^https?:\/\/\S+$/i.test(s.trim());
/** A magnet or an http(s) link to a .torrent, as typed or pasted. */
const linkSource = (s: string): Source | null => (isMagnet(s) ? { magnet: s.trim() } : isLink(s) ? { url: s.trim() } : null);

function SourceStep({ air, onSource }: { air: boolean; onSource: (s: Source) => void }) {
  const api = getApi();
  const [magnet, setMagnet] = useState("");
  const [error, setError] = useState<string | null>(null);
  return (
    <div className="g-src">
      <div className="g-drop">
        <Icon g={G.document} className="g-drop-i" />
        <div>
          <b>{L("Drop a .torrent on the window", "Перетащите .torrent в окно")}</b>
          <div className="muted">{L("or choose a file on disk", "или выберите файл на диске")}</div>
        </div>
        <Button
          icon={G.folder}
          onClick={async () => {
            const f = await act(L("Couldn't open the file picker", "Не удалось открыть выбор файла"), () => api.pickTorrent());
            if (f) onSource({ file: f });
          }}
        >
          {L("Choose .torrent…", "Выбрать .torrent…")}
        </Button>
      </div>
      <div className="g-or">{L("or", "или")}</div>
      <form
        className="g-magnet"
        onSubmit={(e) => {
          e.preventDefault();
          const src = linkSource(magnet);
          if (src) onSource(src);
          else
            setError(
              L(
                "Paste a link that starts with magnet:? or with http:// / https:// and points to a .torrent.",
                "Вставьте ссылку, которая начинается с magnet:? или с http:// / https:// и ведёт на .torrent.",
              ),
            );
        }}
      >
        <Icon g={G.link} />
        <input
          value={magnet}
          onChange={(e) => {
            setMagnet(e.target.value);
            setError(null);
          }}
          placeholder={L("magnet:?xt=urn:btih:… or https://…/file.torrent", "magnet:?xt=urn:btih:… или https://…/file.torrent")}
          aria-label={L("Magnet or http link", "Magnet- или http-ссылка")}
          aria-invalid={!!error}
          aria-describedby={error ? "src-err" : "src-hint"}
          spellCheck={false}
        />
        <Button type="submit" variant="primary">
          {L("Open link", "Открыть ссылку")}
        </Button>
      </form>
      {error ? (
        <p id="src-err" className="field-err">
          {error}
        </p>
      ) : (
        <p id="src-hint" className="cs">
          {air
            ? L(
                "For Air the link opens through the adapter: the file list comes from the link's trackers (and from DHT if it's on for Air), and a .torrent over http downloads through the adapter too.",
                "Для Эфира ссылка открывается через адаптер: список файлов приходит от трекеров из ссылки (и из DHT, если он включён для Эфира), .torrent по http скачивается тоже через адаптер.",
              )
            : L(
                "The file list comes from the link's trackers and DHT, over your regular internet connection.",
                "Список файлов приходит от трекеров из ссылки и из DHT, через обычный интернет.",
              )}
        </p>
      )}
    </div>
  );
}

export function Gate() {
  const api = getApi();
  const gate = useStore((s) => s.gate);
  const openGate = useStore((s) => s.openGate);
  const app = useStore((s) => s.app);
  const snap = useStore((s) => s.snap);
  const toast = useStore((s) => s.toast);
  const setMode = useStore((s) => s.setMode);
  const select = useStore((s) => s.select);

  const [kind, setKind] = useState<Kind>("intake");
  const [source, setSource] = useState<Source | null>(null);
  const [preview, setPreview] = useState<Preview | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [folder, setFolder] = useState<string>("");
  const [airFolder, setAirFolder] = useState<string | null>(null);
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [startNow, setStartNow] = useState(true);
  const [ratio, setRatio] = useState<number | null>(2);
  const [category, setCategory] = useState("");
  const categories = useStore((s) => s.snap?.settings.categories ?? NO_CATEGORIES);
  const [free, setFree] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [retry, setRetry] = useState(0);
  const [mask, setMask] = useState("");
  // the torrent whose files are on screen: switching Air/Intake keeps the choice, a new dialog does not
  const lastHash = useRef<string | null>(null);

  // a new gate: reset everything from what it was opened with
  useEffect(() => {
    if (!gate) return;
    setKind(gate.kind);
    setSource(gate.source);
    setPreview(null);
    setError(null);
    setAirFolder(null);
    setFolder(app?.download_dir ?? "");
    setCategory("");
    setStartNow(true);
    setRatio(snap ? snap.settings.default_ratio_limit : 2);
    lastHash.current = null;
  }, [gate]); // eslint-disable-line react-hooks/exhaustive-deps

  // load the list of files (and, for air, check the folder)
  const air = kind === "air";
  useEffect(() => {
    if (!gate || !source) return;
    let stop = false;
    setLoading(true);
    setError(null);
    api.preview(source, air ? airFolder : null, air ? "air" : "intake").then(
      (p) => {
        if (stop) return;
        setPreview(p);
        const same = lastHash.current === p.info_hash;
        lastHash.current = p.info_hash;
        setSel((cur) => (same && cur.size ? cur : new Set(p.files.map((f) => f.index))));
        setLoading(false);
      },
      (e) => {
        if (stop) return;
        setError(errorText(e));
        setLoading(false);
      },
    );
    return () => {
      stop = true;
    };
  }, [gate, source && sourceKey(source), air, airFolder, retry]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (!folder || air) return setFree(null);
    let stop = false;
    api.freeSpace(folder).then((f) => !stop && setFree(f), () => !stop && setFree(null));
    return () => {
      stop = true;
    };
  }, [folder, air]); // eslint-disable-line react-hooks/exhaustive-deps

  const check = preview?.air ?? null;
  const missing = useMemo(() => new Set(check?.missing ?? []), [check]);
  const wrong = useMemo(() => new Set(check?.wrong_size ?? []), [check]);
  const files: TreeFile[] = useMemo(
    () =>
      (preview?.files ?? []).map((f) => {
        const rel = f.path.join("\\");
        const status = !check ? undefined : missing.has(rel) ? "missing" : wrong.has(rel) ? "size" : "ok";
        return { index: f.index, path: f.path, length: f.length, have: null, status };
      }),
    [preview, check, missing, wrong],
  );
  const chosen = air ? files : files.filter((f) => sel.has(f.index));
  const size = chosen.reduce((a, f) => a + f.length, 0);
  const airReady = air && !!check && check.files_found === check.files_total;
  const already = preview?.already;
  const ready =
    !!preview && !loading && !busy && !already && (air ? airReady : sel.size > 0 && !!folder);
  const linkUp = air ? snap?.link.state === "up" : snap?.intake_link.state === "up";

  const close = () => openGate(null);

  const start = async () => {
    if (!preview || !source) return;
    setBusy(true);
    const hash = await act(L("Couldn't add the torrent", "Не удалось добавить"), () =>
      api.add({
        source,
        kind,
        folder: air ? (check?.folder ?? airFolder ?? "") : folder,
        only_files: air || sel.size === preview.files.length ? null : [...sel],
        start_paused: !air && !startNow,
        ratio_limit: air ? null : ratio,
      }),
    );
    setBusy(false);
    if (!hash) return;
    if (!air && category)
      await act(L("Couldn't set the category", "Не удалось задать категорию"), () => api.setTorrentMeta(hash, null, category, []));
    close();
    setMode(kind);
    select(hash);
    toast(
      air
        ? L(`“${preview.name}” — checking the files, then seeding in Air`, `«${preview.name}» — проверяем файлы и выходим в эфир`)
        : L(`“${preview.name}” — queued in Intake`, `«${preview.name}» — в очереди Приёмной`),
      "ok",
    );
  };

  /** *.mkv or "episode 0?" as a glob, /…/ as a regular expression; matches the file's path. */
  const applyMask = () => {
    const m = mask.trim();
    if (!m) return;
    let re: RegExp;
    try {
      re = m.startsWith("/") && m.lastIndexOf("/") > 0
        ? new RegExp(m.slice(1, m.lastIndexOf("/")), m.slice(m.lastIndexOf("/") + 1) || "i")
        : new RegExp(
            m
              .split(/\s*,\s*/)
              .map((g) => g.replace(/[.+^${}()|[\]\\]/g, "\\$&").replace(/\*/g, ".*").replace(/\?/g, "."))
              .map((g) => `(^|/)${g}$`)
              .join("|"),
            "i",
          );
    } catch {
      toast(
        L("Couldn't read the mask: check the brackets in the regular expression", "Маска не разобралась: проверьте скобки в регулярном выражении"),
        "error",
      );
      return;
    }
    const hit = files.filter((f) => re.test(f.path.join("/"))).map((f) => f.index);
    if (hit.length === 0) toast(L(`No files match “${m}”`, `По маске «${m}» ни одного файла`), "info");
    else setSel(new Set(hit));
  };

  const pickAirFolder = async () => {
    const f = await act(L("Couldn't open the folder picker", "Не удалось открыть выбор папки"), () => api.pickFolder(airFolder));
    if (f) setAirFolder(f);
  };
  const pickFolder = async () => {
    const f = await act(L("Couldn't open the folder picker", "Не удалось открыть выбор папки"), () => api.pickFolder(folder || null));
    if (f) setFolder(f);
  };

  let summary = "";
  if (preview && !air) {
    const n = count(chosen.length, ["file", "files"], ["файл", "файла", "файлов"]);
    summary = L(`Will download ${n}, ${bytes(size)}`, `Скачаем ${n}, ${bytes(size)}`);
  }
  if (preview && air && !check) summary = L("Choose the folder with the files", "Укажите папку с файлами");
  if (preview && air && check)
    summary = airReady
      ? L(
          `Will seed ${count(files.length, ["file", "files"], ["файл", "файла", "файлов"])}, ${bytes(preview.total_bytes)} — read-only`,
          `Раздадим ${count(files.length, ["file", "files"], ["файл", "файла", "файлов"])}, ${bytes(preview.total_bytes)} — только чтение`,
        )
      : L(
          `Missing ${check.files_total - check.files_found} of ${check.files_total}`,
          `Не хватает ${check.files_total - check.files_found} из ${check.files_total}`,
        );

  return (
    <Dialog
      open={!!gate}
      onClose={close}
      width={640}
      className={`gate gate-${kind}`}
      title={L("Before you start", "Перед запуском")}
      sub={preview ? preview.name : source ? L("Getting the file list…", "получаем список файлов…") : L("What are you adding?", "что добавляем?")}
      footer={
        source ? (
          <>
            <span className="g-sum">{summary}</span>
            {preview && !("file" in source) && (
              <Button
                variant="quiet"
                icon={G.save}
                onClick={() =>
                  act(L("Couldn't save the .torrent", "Не удалось сохранить .torrent"), async () => {
                    const path = await api.saveCachedTorrent(preview.info_hash, preview.name);
                    if (path) toast(L(`Saved: ${path}`, `Сохранено: ${path}`), "ok");
                  })
                }
              >
                {L("Save .torrent…", "Сохранить .torrent…")}
              </Button>
            )}
            <Button onClick={close}>{L("Cancel", "Отмена")}</Button>
            <Button variant="primary" size="lg" disabled={!ready} onClick={start} icon={air ? G.upload : G.download}>
              {busy
                ? L("Starting…", "Запускаем…")
                : air
                  ? L("Seed", "Раздать")
                  : startNow
                    ? L("Download", "Скачать")
                    : L("Add paused", "Добавить на паузе")}
            </Button>
          </>
        ) : undefined
      }
    >
      {!source ? (
        <SourceStep air={air} onSource={setSource} />
      ) : (
        <>
          <div className="g-n">{L("1 · What to do", "1 · Что делаем")}</div>
          <div className="g-choice" role="radiogroup" aria-label={L("What to do", "Что делаем")}>
            <button role="radio" aria-checked={!air} className={`gc gc-intake${!air ? " on" : ""}`} onClick={() => setKind("intake")}>
              <Icon g={G.download} />
              <b>{L("Download to Intake", "Скачать в Приёмную")}</b>
              <span>
                {L(
                  "you don't have the files yet — download them, then seed up to the ratio limit",
                  "файлов ещё нет — скачаем, потом раздадим до предела",
                )}
              </span>
            </button>
            <button role="radio" aria-checked={air} className={`gc gc-air${air ? " on" : ""}`} onClick={() => setKind("air")}>
              <Icon g={G.upload} />
              <b>{L("Seed your own files in Air", "Раздать свои файлы в Эфир")}</b>
              <span>{L("only what's already on disk; nothing is written", "только то, что уже лежит на диске; ничего не пишем")}</span>
            </button>
          </div>

          <div className="g-n">{L("2 · Network", "2 · Сеть")}</div>
          <div className={`g-net${air ? "" : " g-net-intake"}${linkUp ? "" : " g-net-wait"}`}>
            <Icon g={!air ? G.globe : linkUp ? G.lock : G.clock} />
            {!air ? (
              <span>
                {L("Regular internet connection, not the VPN", "Обычный интернет, не VPN")}
                {linkUp
                  ? L(" · keeps working when the adapter is gone", " · работает и без адаптера")
                  : L(" · the download session is starting; the torrent waits for it", " · сессия загрузок запускается, раздача подождёт её")}
              </span>
            ) : linkUp ? (
              <span>
                {L("Only through", "Только через")} <b>{snap?.link.state === "up" ? snap.link.adapter : L("the adapter", "адаптер")}</b>
                {L(
                  " · kill switch: if the adapter goes away, traffic stops at once",
                  " · killswitch: если адаптер пропадёт, обмен сразу остановится",
                )}
              </span>
            ) : (
              <span>
                {L(
                  "The adapter isn't up right now. The torrent goes on the list, and traffic starts when the adapter appears.",
                  "Адаптера сейчас нет. Добавим в список, а обмен начнётся, когда он появится.",
                )}
              </span>
            )}
          </div>

          <div className="g-n">
            {L("3 · Files", "3 · Файлы")}
            {preview && (
              <span>
                {count(preview.files.length, ["file", "files"], ["файл", "файла", "файлов"])}, {bytes(preview.total_bytes)}
                {preview.private ? L(" · private tracker", " · закрытый трекер") : ""}
              </span>
            )}
          </div>
          {loading && (
            <div className="g-wait">
              <Spinner />
              {"magnet" in source
                ? air
                  ? L("Asking the link's trackers through the adapter…", "Спрашиваем трекеры из ссылки через адаптер…")
                  : L("Asking the link's trackers and DHT…", "Спрашиваем трекеры из ссылки и DHT…")
                : L("Reading the .torrent…", "Читаем .torrent…")}
            </div>
          )}
          {error && (
            <div className="g-err">
              <Icon g={G.error} />
              <span>{error}</span>
              <Button size="sm" onClick={() => setRetry((n) => n + 1)}>
                {L("Retry", "Повторить")}
              </Button>
            </div>
          )}
          {already && (
            <div className="g-err g-info">
              <Icon g={G.info} />
              <span>
                {already === "air"
                  ? L("This torrent is already in Air.", "Эта раздача уже есть в Эфире.")
                  : L("This torrent is already in Intake.", "Эта раздача уже есть в Приёмной.")}
              </span>
            </div>
          )}
          {preview && !loading && (
            <>
              {air ? (
                <div className={`g-folder${check ? (airReady ? " ok" : " bad") : ""}`}>
                  <Icon g={G.folder} />
                  <div className="g-folder-t">
                    <span>{check ? check.folder : L("Where are the files?", "Где лежат файлы?")}</span>
                    <small>
                      {!check
                        ? L(
                            "Choose the folder — we'll check that every file is there and the sizes match",
                            "Укажите папку — проверим, что все файлы на месте и размеры совпадают",
                          )
                        : airReady
                          ? L(
                              `All ${check.files_total} are in place and the sizes match. The contents are verified after the start.`,
                              `Все ${check.files_total} на месте, размеры совпадают. Содержимое сверим после запуска.`,
                            )
                          : L(
                              `Found ${check.files_found} of ${check.files_total}. Files marked red are missing or have a different size.`,
                              `Найдено ${check.files_found} из ${check.files_total}. Отмеченные красным не найдены или другого размера.`,
                            )}
                    </small>
                  </div>
                  <Button size="sm" onClick={pickAirFolder}>
                    {check ? L("Choose another folder…", "Другая папка…") : L("Choose folder…", "Выбрать папку…")}
                  </Button>
                </div>
              ) : (
                <div className={`g-folder${free != null && free < size ? " bad" : ""}`}>
                  <Icon g={G.folder} />
                  <div className="g-folder-t">
                    <span>{folder || L("No folder chosen", "Папка не выбрана")}</span>
                    <small>
                      {free != null
                        ? free < size
                          ? L(
                              `Not enough space: ${bytes(free)} free, ${bytes(size)} needed. Choose another folder or fewer files.`,
                              `Не хватает места: свободно ${bytes(free)}, нужно ${bytes(size)}`,
                            )
                          : L(`${bytes(free)} free — enough`, `Свободно ${bytes(free)} — хватит`)
                        : L("A multi-file torrent goes into its own subfolder", "Многофайловая раздача ляжет в свою подпапку")}
                    </small>
                  </div>
                  <Button size="sm" onClick={pickFolder}>
                    {L("Change…", "Изменить…")}
                  </Button>
                </div>
              )}
              {!air && (
                <div className="g-pick">
                  <label className="g-mask">
                    <Icon g={G.filter} />
                    <span className="sr">{L("Select files by mask", "Выбрать файлы по маске")}</span>
                    <input
                      value={mask}
                      placeholder={L("mask: *.mkv, episode 0?, or /regex/", "маска: *.mkv, серия 0?, или /регулярное/")}
                      spellCheck={false}
                      onChange={(e) => setMask(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter") {
                          e.preventDefault();
                          applyMask();
                        }
                      }}
                    />
                  </label>
                  <Button size="sm" onClick={applyMask} disabled={!mask.trim()}>
                    {L("Select", "Выбрать")}
                  </Button>
                  <Button size="sm" variant="quiet" onClick={() => setSel(new Set(files.map((f) => f.index)))}>
                    {L("All", "Все")}
                  </Button>
                  <Button size="sm" variant="quiet" onClick={() => setSel(new Set())}>
                    {L("None", "Ничего")}
                  </Button>
                </div>
              )}
              <div className="g-files">
                <FileTree files={files} selected={air ? null : sel} setSelected={setSel} editable={!air} />
              </div>
              {!air && (
                <div className="g-opts">
                  <Check checked={startNow} onChange={setStartNow} label={L("Start now (in queue order)", "Начать сразу (в порядке очереди)")} />
                  {categories.length > 0 && (
                    <label className="g-ratio">
                      {L("Category", "Категория")}
                      <select
                        className="select"
                        value={category}
                        onChange={(e) => {
                          setCategory(e.target.value);
                          // a category with its own folder downloads there
                          const f = categories.find((c) => c.name === e.target.value)?.folder;
                          if (f) setFolder(f);
                        }}
                      >
                        <option value="">{L("None", "Без категории")}</option>
                        {categories.map((c) => (
                          <option key={c.name} value={c.name}>
                            {c.name}
                          </option>
                        ))}
                      </select>
                    </label>
                  )}
                  <label className="g-ratio">
                    {L("After download, seed up to", "Раздавать после загрузки до")}
                    <select
                      className="select"
                      value={ratio == null ? "" : String(ratio)}
                      onChange={(e) => setRatio(e.target.value ? Number(e.target.value) : null)}
                    >
                      <option value="1">{L("1.0×", "1,0×")}</option>
                      <option value="1.5">{L("1.5×", "1,5×")}</option>
                      <option value="2">{L("2.0×", "2,0×")}</option>
                      <option value="3">{L("3.0×", "3,0×")}</option>
                      <option value="">{L("no limit", "без предела")}</option>
                    </select>
                  </label>
                </div>
              )}
            </>
          )}
        </>
      )}
    </Dialog>
  );
}

export { isMagnet, linkSource };
