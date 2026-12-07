// Per-torrent controls in the details panel: name, category, tags, limits, seeding, queue, storage;
// the torrent's own facts; and its tracker list.

import { useEffect, useState } from "react";
import type { Torrent, TorrentInfo, TrackerRow } from "../api/types";
import { bytes, day } from "../format";
import { count, L } from "../i18n";
import { act, getApi, NO_CATEGORIES, useStore } from "../store";
import { Button, Check, G, IconButton } from "./ui";

/** "" or anything that is not a positive number means "no limit". */
const num = (s: string): number | null => {
  const n = Number(s.trim());
  return s.trim() === "" || !isFinite(n) || n <= 0 ? null : Math.round(n);
};
const str = (n: number | null) => (n == null ? "" : String(n));

function Field({ id, label, hint, children }: { id: string; label: string; hint?: string; children: React.ReactNode }) {
  return (
    <div className="to-f">
      <label htmlFor={id}>{label}</label>
      {children}
      {hint && <small>{hint}</small>}
    </div>
  );
}

export function TorrentOptions({ t }: { t: Torrent }) {
  const api = getApi();
  const categories = useStore((s) => s.snap?.settings.categories ?? NO_CATEGORIES);
  const toast = useStore((s) => s.toast);
  const intake = t.kind === "intake";
  const [name, setName] = useState(t.display_name ?? "");
  const [category, setCategory] = useState(t.category ?? "");
  const [tags, setTags] = useState(t.tags.join(", "));
  const [up, setUp] = useState(str(t.up_limit_kib));
  const [down, setDown] = useState(str(t.down_limit_kib));
  const [peers, setPeers] = useState(str(t.peer_limit));
  const [seedTime, setSeedTime] = useState(str(t.seed_time_limit_mins));
  const [moving, setMoving] = useState(false);
  // another torrent opened in the same panel: start from its values
  useEffect(() => {
    setName(t.display_name ?? "");
    setCategory(t.category ?? "");
    setTags(t.tags.join(", "));
    setUp(str(t.up_limit_kib));
    setDown(str(t.down_limit_kib));
    setPeers(str(t.peer_limit));
    setSeedTime(str(t.seed_time_limit_mins));
  }, [t.info_hash]); // eslint-disable-line react-hooks/exhaustive-deps

  const tagList = tags
    .split(",")
    .map((x) => x.trim())
    .filter(Boolean);
  const metaDirty =
    name !== (t.display_name ?? "") || category !== (t.category ?? "") || tagList.join("\n") !== t.tags.join("\n");
  const limitsDirty = num(up) !== t.up_limit_kib || num(down) !== t.down_limit_kib || num(peers) !== t.peer_limit;
  const kibHint = L("KiB/s; empty = only the overall limit", "КиБ/с; пусто — только общий предел");

  return (
    <div className="dt-body to">
      <h4>{L("Name and category", "Название и категория")}</h4>
      <Field id="to-name" label={L("Name in the list", "Название в списке")} hint={L("Files on disk keep their names.", "Файлы на диске не переименовываются.")}>
        <input id="to-name" className="input" value={name} placeholder={t.original_name} onChange={(e) => setName(e.target.value)} />
      </Field>
      <div className="to-2">
        <Field id="to-cat" label={L("Category", "Категория")}>
          <select id="to-cat" className="select" value={category} onChange={(e) => setCategory(e.target.value)}>
            <option value="">{L("No category", "Без категории")}</option>
            {categories.map((c) => (
              <option key={c.name} value={c.name}>
                {c.name}
              </option>
            ))}
          </select>
        </Field>
        <Field id="to-tags" label={L("Tags", "Метки")} hint={L("Separate with commas", "Через запятую")}>
          <input id="to-tags" className="input" value={tags} placeholder={L("e.g. linux, iso", "например, linux, iso")} onChange={(e) => setTags(e.target.value)} />
        </Field>
      </div>
      {metaDirty && (
        <div className="to-apply">
          <Button
            variant="primary"
            size="sm"
            onClick={() =>
              act(L("Couldn't save the name and category", "Не удалось сохранить название и категорию"), () =>
                api.setTorrentMeta(t.info_hash, name.trim() || null, category || null, tagList),
              )
            }
          >
            {L("Save", "Сохранить")}
          </Button>
        </div>
      )}

      <h4>{L("Limits for this torrent", "Пределы этой раздачи")}</h4>
      <div className={intake ? "to-3" : "to-2"}>
        <Field id="to-up" label={L("Upload", "Отдача")} hint={kibHint}>
          <input id="to-up" className="input" inputMode="numeric" value={up} placeholder="∞" onChange={(e) => setUp(e.target.value)} />
        </Field>
        {intake && (
          <Field id="to-down" label={L("Download", "Приём")} hint={kibHint}>
            <input id="to-down" className="input" inputMode="numeric" value={down} placeholder="∞" onChange={(e) => setDown(e.target.value)} />
          </Field>
        )}
        <Field id="to-peers" label={L("Peers at most", "Пиров не больше")} hint={L("Empty = the default", "Пусто — как по умолчанию")}>
          <input id="to-peers" className="input" inputMode="numeric" value={peers} placeholder="∞" onChange={(e) => setPeers(e.target.value)} />
        </Field>
      </div>
      {limitsDirty && (
        <div className="to-apply">
          <Button
            variant="primary"
            size="sm"
            onClick={() =>
              act(L("Couldn't set the limits", "Не удалось задать пределы"), () =>
                api.setTorrentLimits(t.info_hash, num(up), intake ? num(down) : null, num(peers)),
              )
            }
          >
            {L("Apply limits", "Применить пределы")}
          </Button>
        </div>
      )}

      {intake && (
        <>
          <h4>{L("Seeding after download", "Раздача после загрузки")}</h4>
          <Field
            id="to-seedtime"
            label={L("Stop after, minutes", "Остановить через, минут")}
            hint={L(
              "Seeding stops at the ratio limit (on Overview) or after this time, whichever comes first. Empty = no time limit.",
              "Раздача остановится на пределе раздачи (на «Обзоре») или через это время — что наступит раньше. Пусто — без предела по времени.",
            )}
          >
            <div className="to-inline">
              <input id="to-seedtime" className="input" inputMode="numeric" value={seedTime} placeholder="∞" onChange={(e) => setSeedTime(e.target.value)} />
              {num(seedTime) !== t.seed_time_limit_mins && (
                <Button
                  size="sm"
                  variant="primary"
                  onClick={() =>
                    act(L("Couldn't set the seeding time", "Не удалось задать время раздачи"), () =>
                      api.setSeedLimits(t.info_hash, t.ratio_limit, num(seedTime)),
                    )
                  }
                >
                  {L("Apply", "Применить")}
                </Button>
              )}
            </div>
          </Field>
        </>
      )}

      {(t.kind === "air" || t.finished) && (
        <>
          <h4>{L("Seeding", "Раздача")}</h4>
          <Check
            checked={t.super_seeding}
            onChange={(v) => act(L("Couldn't switch super seeding", "Не удалось переключить суперсид"), () => api.setSuperSeeding(t.info_hash, v))}
            label={
              <span className="set-check">
                <b>{L("Super seeding", "Суперсид")}</b>
                <small>
                  {L(
                    "For a new release with few seeds: each peer gets one rare piece at a time, so every piece leaves you about once and the peers trade the rest among themselves.",
                    "Для нового релиза, где мало раздающих: каждый пир получает по одному редкому куску, так что каждый кусок уходит от вас примерно один раз, а остальным пиры обмениваются сами.",
                  )}
                </small>
              </span>
            }
          />
        </>
      )}

      <h4>{L("Queue", "Очередь")}</h4>
      <Check
        checked={t.forced}
        onChange={(v) => act(L("Couldn't change forced start", "Не удалось изменить принудительный запуск"), () => api.setForced(t.info_hash, v))}
        label={
          <span className="set-check">
            <b>{L("Force start", "Запускать вне очереди")}</b>
            <small>
              {L(
                "Runs now and ignores the download and seeding queues until you pause it.",
                "Работает сразу и не ждёт очереди загрузок и раздач, пока вы не поставите паузу.",
              )}
            </small>
          </span>
        }
      />

      {intake && (
        <>
          <h4>{L("Where the files are", "Где лежат файлы")}</h4>
          <div className="dt-path">
            <span title={t.folder}>{t.folder}</span>
            <Button
              size="sm"
              icon={G.folder}
              disabled={moving}
              onClick={async () => {
                const to = await act(L("Couldn't open the folder picker", "Не удалось открыть выбор папки"), () => api.pickFolder(null));
                if (!to) return;
                setMoving(true);
                await act(L("Couldn't move the files", "Не удалось перенести файлы"), async () => {
                  await api.moveStorage(t.info_hash, to);
                  toast(L(`Moved to ${to}`, `Перенесено в ${to}`), "ok");
                });
                setMoving(false);
              }}
            >
              {moving ? L("Moving…", "Переносим…") : L("Move…", "Перенести…")}
            </Button>
          </div>
        </>
      )}
    </div>
  );
}

/** Facts from the .torrent file, and its magnet link. */
export function TorrentInfoBlock({ t }: { t: Torrent }) {
  const api = getApi();
  const [info, setInfo] = useState<TorrentInfo | null>(null);
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    let stop = false;
    setInfo(null);
    api.torrentInfo(t.info_hash).then((i) => !stop && setInfo(i), () => {});
    return () => {
      stop = true;
    };
  }, [t.info_hash]); // eslint-disable-line react-hooks/exhaustive-deps
  if (!info) return null;
  const made = info.creation_unix ? new Date(info.creation_unix * 1000) : null;
  const rows: [string, React.ReactNode][] = [];
  if (made) rows.push([L("Created", "Создан"), `${day(made)} ${made.getFullYear()}`]);
  if (info.created_by) rows.push([L("Created with", "Чем создан"), info.created_by]);
  rows.push([
    L("Pieces", "Куски"),
    L(`${count(info.pieces, ["piece", "pieces"], ["кусок", "куска", "кусков"])} of ${bytes(info.piece_length)}`, `${count(info.pieces, ["piece", "pieces"], ["кусок", "куска", "кусков"])} по ${bytes(info.piece_length)}`),
  ]);
  if (t.web_seeds > 0)
    rows.push([
      L("Web seeds", "Веб-сиды"),
      L(`${t.web_seeds} HTTP source${t.web_seeds === 1 ? "" : "s"}, used while downloading`, `${t.web_seeds} HTTP-источника, качаем и с них`),
    ]);
  if (info.private)
    rows.push([L("Private", "Закрытый"), L("yes: no DHT and no peer exchange", "да: без DHT и обмена пирами")]);
  if (info.comment) rows.push([L("Comment", "Комментарий"), <span className="to-wrap">{info.comment}</span>]);
  return (
    <>
      <h4>{L("About the torrent", "О торренте")}</h4>
      <dl className="dt-kv">
        {rows.map(([k, v]) => (
          <div key={k}>
            <dt>{k}</dt>
            <dd>{v}</dd>
          </div>
        ))}
      </dl>
      <Button
        size="sm"
        icon={copied ? G.check : G.link}
        onClick={() =>
          act(L("Couldn't make the magnet link", "Не удалось получить magnet-ссылку"), async () => {
            await navigator.clipboard.writeText(await api.magnetLink(t.info_hash));
            setCopied(true);
            setTimeout(() => setCopied(false), 1500);
          })
        }
      >
        {copied ? L("Copied", "Скопировано") : L("Copy magnet link", "Скопировать magnet-ссылку")}
      </Button>
    </>
  );
}

/** The tracker addresses of a torrent: add, remove, announce now. */
export function TrackerEditor({ t }: { t: Torrent }) {
  const api = getApi();
  const toast = useStore((s) => s.toast);
  const [rows, setRows] = useState<TrackerRow[] | null>(null);
  const [text, setText] = useState("");
  const load = () => api.trackers(t.info_hash).then(setRows, () => setRows([]));
  useEffect(() => {
    setRows(null);
    load();
  }, [t.info_hash]); // eslint-disable-line react-hooks/exhaustive-deps
  const urls = text
    .split(/\s+/)
    .map((x) => x.trim())
    .filter(Boolean);
  return (
    <div className="to-tr">
      <div className="dt-row">
        <h4>{L("Tracker addresses", "Адреса трекеров")}</h4>
        <div className="sp" />
        <Button
          size="sm"
          icon={G.refresh}
          onClick={() =>
            act(L("Couldn't announce", "Не удалось обратиться к трекерам"), async () => {
              await api.reannounce(t.info_hash);
              toast(L("Asking the trackers now", "Спрашиваем трекеры сейчас"), "ok");
            })
          }
        >
          {L("Announce now", "Обновить сейчас")}
        </Button>
      </div>
      {rows == null ? (
        <p className="cs">{L("Loading…", "Загружаем…")}</p>
      ) : (
        <ul className="to-urls">
          {rows.map((r) => (
            <li key={r.index}>
              <bdi className="mono" title={r.url}>
                {r.url}
              </bdi>
              <IconButton
                g={G.delete}
                label={L(`Remove ${r.url}`, `Убрать ${r.url}`)}
                onClick={() => act(L("Couldn't remove the tracker", "Не удалось убрать трекер"), () => api.removeTracker(t.info_hash, r.index)).then(load)}
              />
            </li>
          ))}
        </ul>
      )}
      <label className="sr" htmlFor="to-add-tr">
        {L("Tracker addresses to add, one per line", "Адреса трекеров, по одному в строке")}
      </label>
      <textarea
        id="to-add-tr"
        className="input to-ta"
        rows={2}
        value={text}
        spellCheck={false}
        placeholder="udp://tracker.example.org:1337/announce"
        onChange={(e) => setText(e.target.value)}
      />
      <div className="to-apply">
        <Button
          size="sm"
          icon={G.add}
          disabled={urls.length === 0}
          onClick={() =>
            act(L("Couldn't add the trackers", "Не удалось добавить трекеры"), async () => {
              await api.addTrackers(t.info_hash, urls);
              setText("");
              await load();
            })
          }
        >
          {L("Add trackers", "Добавить трекеры")}
        </Button>
      </div>
    </div>
  );
}
