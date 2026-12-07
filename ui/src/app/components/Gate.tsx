import { useEffect, useMemo, useRef, useState } from "react";
import type { Kind, Preview, Source } from "../api/types";
import { bytes, count } from "../format";
import { act, errorText, getApi, useStore } from "../store";
import { Dialog } from "./Dialog";
import { FileTree, type TreeFile } from "./FileTree";
import { Button, Check, G, Icon, Spinner } from "./ui";

const sourceKey = (s: Source) => ("magnet" in s ? s.magnet : "url" in s ? s.url : s.file);
const isMagnet = (s: string) => /^magnet:\?/i.test(s.trim());
const isLink = (s: string) => /^https?:\/\/\S+$/i.test(s.trim());
/** A magnet or an http(s) link to a .torrent, as typed or pasted. */
const linkSource = (s: string): Source | null => (isMagnet(s) ? { magnet: s.trim() } : isLink(s) ? { url: s.trim() } : null);

function SourceStep({ onSource }: { onSource: (s: Source) => void }) {
  const api = getApi();
  const [magnet, setMagnet] = useState("");
  const [error, setError] = useState<string | null>(null);
  return (
    <div className="g-src">
      <div className="g-drop">
        <Icon g={G.document} className="g-drop-i" />
        <div>
          <b>Перетащите .torrent в окно</b>
          <div className="muted">или выберите файл на диске</div>
        </div>
        <Button
          icon={G.folder}
          onClick={async () => {
            const f = await act("Не удалось открыть выбор файла", () => api.pickTorrent());
            if (f) onSource({ file: f });
          }}
        >
          Выбрать .torrent…
        </Button>
      </div>
      <div className="g-or">или</div>
      <form
        className="g-magnet"
        onSubmit={(e) => {
          e.preventDefault();
          const src = linkSource(magnet);
          if (src) onSource(src);
          else setError("Вставьте ссылку, которая начинается с magnet:? или с http:// / https:// и ведёт на .torrent.");
        }}
      >
        <Icon g={G.link} />
        <input
          value={magnet}
          onChange={(e) => {
            setMagnet(e.target.value);
            setError(null);
          }}
          placeholder="magnet:?xt=urn:btih:… или https://…/file.torrent"
          aria-label="Magnet- или http-ссылка"
          aria-invalid={!!error}
          aria-describedby={error ? "src-err" : "src-hint"}
          spellCheck={false}
        />
        <Button type="submit" variant="primary">
          Открыть ссылку
        </Button>
      </form>
      {error ? (
        <p id="src-err" className="field-err">
          {error}
        </p>
      ) : (
        <p id="src-hint" className="cs">
          Ссылка открывается через адаптер: список файлов приходит от трекеров из ссылки (и из DHT, если он включён в
          настройках), .torrent по http скачивается тоже через адаптер.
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
  const [free, setFree] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [retry, setRetry] = useState(0);
  const [mask, setMask] = useState("");
  // the torrent whose files are on screen: switching Эфир/Приёмная keeps the choice, a new dialog does not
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
    api.preview(source, air ? airFolder : null).then(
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
  const linkUp = snap?.link.state === "up";

  const close = () => openGate(null);

  const start = async () => {
    if (!preview || !source) return;
    setBusy(true);
    const hash = await act("Не удалось добавить", () =>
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
    close();
    setMode(kind);
    select(hash);
    toast(air ? `«${preview.name}» — проверяем файлы и выходим в эфир` : `«${preview.name}» — в очереди Приёмной`, "ok");
  };

  /** *.mkv or "серия 0?" as a glob, /…/ as a regular expression; matches the file's path. */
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
      toast("Маска не разобралась: проверьте скобки в регулярном выражении", "error");
      return;
    }
    const hit = files.filter((f) => re.test(f.path.join("/"))).map((f) => f.index);
    if (hit.length === 0) toast(`По маске «${m}» ни одного файла`, "info");
    else setSel(new Set(hit));
  };

  const pickAirFolder = async () => {
    const f = await act("Не удалось открыть выбор папки", () => api.pickFolder(airFolder));
    if (f) setAirFolder(f);
  };
  const pickFolder = async () => {
    const f = await act("Не удалось открыть выбор папки", () => api.pickFolder(folder || null));
    if (f) setFolder(f);
  };

  let summary = "";
  if (preview && !air) summary = `Скачаем ${count(chosen.length, "файл", "файла", "файлов")}, ${bytes(size)}`;
  if (preview && air && !check) summary = "Укажите папку с файлами";
  if (preview && air && check)
    summary = airReady
      ? `Раздадим ${count(files.length, "файл", "файла", "файлов")}, ${bytes(preview.total_bytes)} — только чтение`
      : `Не хватает ${check.files_total - check.files_found} из ${check.files_total}`;

  return (
    <Dialog
      open={!!gate}
      onClose={close}
      width={640}
      className={`gate gate-${kind}`}
      title="Перед запуском"
      sub={preview ? preview.name : source ? "получаем список файлов…" : "что добавляем?"}
      footer={
        source ? (
          <>
            <span className="g-sum">{summary}</span>
            {preview && !("file" in source) && (
              <Button
                variant="quiet"
                icon={G.save}
                onClick={() =>
                  act("Не удалось сохранить .torrent", async () => {
                    const path = await api.saveCachedTorrent(preview.info_hash, preview.name);
                    if (path) toast(`Сохранено: ${path}`, "ok");
                  })
                }
              >
                Сохранить .torrent…
              </Button>
            )}
            <Button onClick={close}>Отмена</Button>
            <Button variant="primary" size="lg" disabled={!ready} onClick={start} icon={air ? G.upload : G.download}>
              {busy ? "Запускаем…" : air ? "Раздать" : startNow ? "Скачать" : "Добавить на паузе"}
            </Button>
          </>
        ) : undefined
      }
    >
      {!source ? (
        <SourceStep onSource={setSource} />
      ) : (
        <>
          <div className="g-n">1 · Что делаем</div>
          <div className="g-choice" role="radiogroup" aria-label="Что делаем">
            <button role="radio" aria-checked={!air} className={`gc gc-intake${!air ? " on" : ""}`} onClick={() => setKind("intake")}>
              <Icon g={G.download} />
              <b>Скачать в Приёмную</b>
              <span>файлов ещё нет — скачаем, потом раздадим до предела</span>
            </button>
            <button role="radio" aria-checked={air} className={`gc gc-air${air ? " on" : ""}`} onClick={() => setKind("air")}>
              <Icon g={G.upload} />
              <b>Раздать свои файлы в Эфир</b>
              <span>только то, что уже лежит на диске; ничего не пишем</span>
            </button>
          </div>

          <div className="g-n">2 · Сеть</div>
          <div className={`g-net${linkUp ? "" : " g-net-wait"}`}>
            <Icon g={linkUp ? G.lock : G.clock} />
            {linkUp ? (
              <span>
                Только через <b>{snap?.link.state === "up" ? snap.link.adapter : "адаптер"}</b> · killswitch: если адаптер
                пропадёт, обмен сразу остановится
              </span>
            ) : (
              <span>Адаптера сейчас нет. Добавим в список, а обмен начнётся, когда он появится.</span>
            )}
          </div>

          <div className="g-n">
            3 · Файлы
            {preview && (
              <span>
                {count(preview.files.length, "файл", "файла", "файлов")}, {bytes(preview.total_bytes)}
                {preview.private ? " · закрытый трекер" : ""}
              </span>
            )}
          </div>
          {loading && (
            <div className="g-wait">
              <Spinner />
              {"magnet" in source ? "Спрашиваем трекеры из ссылки через адаптер…" : "Читаем .torrent…"}
            </div>
          )}
          {error && (
            <div className="g-err">
              <Icon g={G.error} />
              <span>{error}</span>
              <Button size="sm" onClick={() => setRetry((n) => n + 1)}>
                Повторить
              </Button>
            </div>
          )}
          {already && (
            <div className="g-err g-info">
              <Icon g={G.info} />
              <span>Эта раздача уже есть {already === "air" ? "в Эфире" : "в Приёмной"}.</span>
            </div>
          )}
          {preview && !loading && (
            <>
              {air ? (
                <div className={`g-folder${check ? (airReady ? " ok" : " bad") : ""}`}>
                  <Icon g={G.folder} />
                  <div className="g-folder-t">
                    <span>{check ? check.folder : "Где лежат файлы?"}</span>
                    <small>
                      {!check
                        ? "Укажите папку — проверим, что все файлы на месте и размеры совпадают"
                        : airReady
                          ? `Все ${check.files_total} на месте, размеры совпадают. Содержимое сверим после запуска.`
                          : `Найдено ${check.files_found} из ${check.files_total}. Отмеченные красным не найдены или другого размера.`}
                    </small>
                  </div>
                  <Button size="sm" onClick={pickAirFolder}>
                    {check ? "Другая папка…" : "Выбрать папку…"}
                  </Button>
                </div>
              ) : (
                <div className={`g-folder${free != null && free < size ? " bad" : ""}`}>
                  <Icon g={G.folder} />
                  <div className="g-folder-t">
                    <span>{folder || "Папка не выбрана"}</span>
                    <small>
                      {free != null
                        ? free < size
                          ? `Не хватает места: свободно ${bytes(free)}, нужно ${bytes(size)}`
                          : `Свободно ${bytes(free)} — хватит`
                        : "Многофайловая раздача ляжет в свою подпапку"}
                    </small>
                  </div>
                  <Button size="sm" onClick={pickFolder}>
                    Изменить…
                  </Button>
                </div>
              )}
              {!air && (
                <div className="g-pick">
                  <label className="g-mask">
                    <Icon g={G.filter} />
                    <span className="sr">Выбрать файлы по маске</span>
                    <input
                      value={mask}
                      placeholder="маска: *.mkv, серия 0?, или /регулярное/"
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
                    Выбрать
                  </Button>
                  <Button size="sm" variant="quiet" onClick={() => setSel(new Set(files.map((f) => f.index)))}>
                    Все
                  </Button>
                  <Button size="sm" variant="quiet" onClick={() => setSel(new Set())}>
                    Ничего
                  </Button>
                </div>
              )}
              <div className="g-files">
                <FileTree files={files} selected={air ? null : sel} setSelected={setSel} editable={!air} />
              </div>
              {!air && (
                <div className="g-opts">
                  <Check checked={startNow} onChange={setStartNow} label="Начать сразу (в порядке очереди)" />
                  <label className="g-ratio">
                    Раздавать после загрузки до
                    <select
                      className="select"
                      value={ratio == null ? "" : String(ratio)}
                      onChange={(e) => setRatio(e.target.value ? Number(e.target.value) : null)}
                    >
                      <option value="1">1,0×</option>
                      <option value="1.5">1,5×</option>
                      <option value="2">2,0×</option>
                      <option value="3">3,0×</option>
                      <option value="">без предела</option>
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
