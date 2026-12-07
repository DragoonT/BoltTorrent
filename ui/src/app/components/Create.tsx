import { useEffect, useState } from "react";
import type { Created } from "../api/types";
import { bytes, percent } from "../format";
import { count, L } from "../i18n";
import { act, errorText, getApi, useStore } from "../store";
import { Dialog } from "./Dialog";
import { Button, Check, G, Icon, Spinner } from "./ui";

const pieceSizes = (): { v: number | null; l: string }[] => [
  { v: null, l: L("automatic", "сам подберу") },
  { v: 256 * 1024, l: L("256 KB", "256 КБ") },
  { v: 1024 * 1024, l: L("1 MB", "1 МБ") },
  { v: 4 * 1024 * 1024, l: L("4 MB", "4 МБ") },
  { v: 8 * 1024 * 1024, l: L("8 MB", "8 МБ") },
  { v: 16 * 1024 * 1024, l: L("16 MB", "16 МБ") },
];

/** Makes a .torrent from a file or a folder, as rqbit's "create" does, and can seed it right away. */
export function Create() {
  const api = getApi();
  const open = useStore((s) => s.openCreate);
  const isOpen = useStore((s) => s.createOpen);
  const toast = useStore((s) => s.toast);
  const setMode = useStore((s) => s.setMode);
  const select = useStore((s) => s.select);
  const [path, setPath] = useState("");
  const [name, setName] = useState("");
  const [trackers, setTrackers] = useState("");
  const [priv, setPriv] = useState(true);
  const [piece, setPiece] = useState<string>("");
  const [comment, setComment] = useState("");
  const [seed, setSeed] = useState(true);
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<[number, number] | null>(null);
  const [errors, setErrors] = useState<{ path?: string; trackers?: string; form?: string }>({});
  const [done, setDone] = useState<Created | null>(null);

  useEffect(() => {
    if (!isOpen) return;
    setPath("");
    setName("");
    setTrackers("");
    setPriv(true);
    setPiece("");
    setComment("");
    setSeed(true);
    setErrors({});
    setDone(null);
    setProgress(null);
  }, [isOpen]);

  useEffect(() => {
    if (!busy) return;
    const id = setInterval(() => api.createProgress().then(setProgress, () => {}), 400);
    return () => clearInterval(id);
  }, [busy]); // eslint-disable-line react-hooks/exhaustive-deps

  const leaf = path.split(/[\\/]/).filter(Boolean).pop() ?? "";
  const list = trackers
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);

  const submit = async () => {
    const e: typeof errors = {};
    if (!path) e.path = L("Choose the file or folder to make the .torrent from.", "Выберите файл или папку, из которых делать .torrent.");
    const bad = list.filter((t) => !/^(https?|udp):\/\/\S+$/i.test(t));
    if (bad.length)
      e.trackers = L(
        `A tracker address starts with http://, https:// or udp:// — this one doesn't: ${bad[0]}`,
        `Адрес трекера начинается с http://, https:// или udp:// — не подходит: ${bad[0]}`,
      );
    if (priv && list.length === 0)
      e.trackers = L(
        "A private torrent needs a tracker: paste the announce URL from your tracker.",
        "У закрытой раздачи должен быть трекер: вставьте адрес анонса со своего трекера.",
      );
    setErrors(e);
    if (Object.keys(e).length) {
      document.getElementById(e.path ? "cr-path" : "cr-trackers")?.focus();
      return;
    }
    const output = await act(L("Couldn't open the save dialog", "Не удалось открыть выбор места"), () =>
      api.pickSaveTorrent(`${name || leaf || "release"}.torrent`),
    );
    if (!output) return;
    setBusy(true);
    try {
      const res = await api.createTorrent({
        path,
        name: name.trim() || null,
        trackers: list,
        private: priv,
        piece_length: piece ? Number(piece) : null,
        comment: comment.trim() || null,
        output,
        seed,
      });
      setDone(res);
      if (seed) {
        setMode("air");
        select(res.info_hash);
      }
      toast(
        seed
          ? L(`“${res.name}” created and seeding in Air`, `«${res.name}» создан и раздаётся в Эфире`)
          : L(`“${res.name}” created`, `«${res.name}» создан`),
        "ok",
      );
    } catch (err) {
      setErrors({
        form: L(
          `Couldn't create the .torrent: ${errorText(err)}. Check that the files can be read.`,
          `Не получилось создать .torrent: ${errorText(err)}. Проверьте, что файлы доступны для чтения.`,
        ),
      });
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  return (
    <Dialog
      open={isOpen}
      onClose={() => !busy && open(false)}
      width={620}
      title={L("Create .torrent", "Создать .torrent")}
      sub={L(
        "From your own file or folder, for example for a new release on a tracker.",
        "Из своего файла или папки, например для новой раздачи на трекере.",
      )}
      className="gate-air"
      footer={
        done ? (
          <>
            <span className="g-sum">
              {L(
                `Done: ${count(done.pieces, ["piece", "pieces"], ["кусок", "куска", "кусков"])} of ${bytes(done.piece_length)}`,
                `Готово: ${count(done.pieces, ["piece", "pieces"], ["кусок", "куска", "кусков"])} по ${bytes(done.piece_length)}`,
              )}
            </span>
            <Button icon={G.folder} onClick={() => act(L("Couldn't open the folder", "Не удалось открыть папку"), () => api.reveal(done.file))}>
              {L("Show file", "Показать файл")}
            </Button>
            <Button variant="primary" onClick={() => open(false)}>
              {L("Close", "Закрыть")}
            </Button>
          </>
        ) : (
          <>
            <Button onClick={() => open(false)} disabled={busy}>
              {L("Cancel", "Отмена")}
            </Button>
            <Button variant="primary" size="lg" icon={G.create} onClick={submit} disabled={busy}>
              {busy ? L("Creating…", "Создаём…") : L("Create .torrent", "Создать .torrent")}
            </Button>
          </>
        )
      }
    >
      {done ? (
        <div className="cr-done">
          <Icon g={G.check} className="cr-ok" />
          <div>
            <b>{done.name}</b>
            <div className="muted">
              {bytes(done.total_bytes)} · {L("hash", "хеш")} <code>{done.info_hash}</code>
            </div>
            <div className="muted">{done.file}</div>
          </div>
        </div>
      ) : (
        <div className="form">
          <div className="field">
            <span id="cr-path-l">{L("What to seed", "Что раздавать")}</span>
            <div className={`g-folder${errors.path ? " bad" : ""}`}>
              <Icon g={G.folder} />
              <div className="g-folder-t">
                <span>{path || L("Nothing chosen", "Ничего не выбрано")}</span>
                {errors.path && <small id="cr-path-e">{errors.path}</small>}
              </div>
              <Button
                id="cr-path"
                size="sm"
                aria-describedby={errors.path ? "cr-path-e" : undefined}
                onClick={async () => {
                  const f = await act(L("Couldn't open the folder picker", "Не удалось открыть выбор папки"), () => api.pickFolder(path || null));
                  if (f) setPath(f);
                }}
              >
                {L("Folder…", "Папка…")}
              </Button>
              <Button
                size="sm"
                onClick={async () => {
                  const f = await act(L("Couldn't open the file picker", "Не удалось открыть выбор файла"), () => api.pickFile(path || null));
                  if (f) setPath(f);
                }}
              >
                {L("File…", "Файл…")}
              </Button>
            </div>
          </div>
          <label className="field">
            <span>{L("Name", "Название")}</span>
            <input
              className="input"
              value={name}
              placeholder={leaf || L("same as the folder", "как у папки")}
              onChange={(e) => setName(e.target.value)}
            />
          </label>
          <label className="field">
            <span>{L("Trackers, one per line", "Трекеры, по одному в строке")}</span>
            <textarea
              id="cr-trackers"
              className={errors.trackers ? "bad" : ""}
              rows={3}
              spellCheck={false}
              value={trackers}
              placeholder="http://bt.t-example.org/ann?pk=…"
              aria-invalid={!!errors.trackers}
              aria-describedby={errors.trackers ? "cr-tr-e" : "cr-tr-h"}
              onChange={(e) => setTrackers(e.target.value)}
            />
          </label>
          {errors.trackers ? (
            <p id="cr-tr-e" className="field-err">
              {errors.trackers}
            </p>
          ) : (
            <p id="cr-tr-h" className="cs">
              {L(
                "For private trackers, use the announce URL from the tracker's rules. After posting, still download the .torrent from the topic page: it holds your personal key.",
                "Для закрытых трекеров — адрес анонса из правил трекера. После публикации всё равно скачайте .torrent со страницы темы: в нём ваш личный ключ.",
              )}
            </p>
          )}
          <div className="form-row">
            <label className="field">
              <span>{L("Piece size", "Размер куска")}</span>
              <select className="select" value={piece} onChange={(e) => setPiece(e.target.value)}>
                {pieceSizes().map((p) => (
                  <option key={p.l} value={p.v ?? ""}>
                    {p.l}
                  </option>
                ))}
              </select>
            </label>
            <label className="field grow">
              <span>{L("Comment", "Комментарий")}</span>
              <input className="input" value={comment} onChange={(e) => setComment(e.target.value)} />
            </label>
          </div>
          <Check
            checked={priv}
            onChange={setPriv}
            label={L(
              "Private torrent: no DHT or peer exchange, tracker only",
              "Закрытая раздача (private): без DHT и обмена пирами, только трекер",
            )}
          />
          <Check checked={seed} onChange={setSeed} label={L("Seed in Air from this folder right away", "Сразу раздавать в Эфире из этой папки")} />
          {busy && (
            <div className="g-wait">
              <Spinner />
              {progress
                ? L(
                    `Hashing: ${percent(progress[0] / Math.max(1, progress[1]))} of ${bytes(progress[1])}`,
                    `Считаем хеши: ${percent(progress[0] / Math.max(1, progress[1]))} из ${bytes(progress[1])}`,
                  )
                : L("Getting ready…", "Готовимся…")}
            </div>
          )}
          {errors.form && (
            <div className="g-err" role="alert">
              <Icon g={G.error} />
              <span>{errors.form}</span>
            </div>
          )}
        </div>
      )}
    </Dialog>
  );
}
