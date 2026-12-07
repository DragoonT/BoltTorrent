import type { AfterDone, Kind, Torrent } from "../api/types";
import { ago, bytes, clock, ratio, speed } from "../format";
import { L } from "../i18n";
import { contentGlyph, eventFor, eventText, eventTone } from "../present";
import { act, getApi, torrentsOf, useStore } from "../store";
import { Heatmap } from "./Heatmap";
import { Card, G, Icon, IconButton, Segmented } from "./ui";

function Journal({ mode }: { mode: Kind }) {
  const events = useStore((s) => s.events);
  const snap = useStore((s) => s.snap);
  const select = useStore((s) => s.select);
  const kindOf = (h: string) => snap?.torrents.find((t) => t.info_hash === h)?.kind ?? null;
  const list = events.filter((e) => eventFor(e, mode, kindOf)).slice(0, 30);
  return (
    <Card title={L("Journal", "Журнал")} aside={list.length ? ago(list[0].at_unix) : undefined} className="card-grow">
      {list.length === 0 ? (
        <p className="cs">{L("Adapter drops, tracker errors and copies sent will show up here.", "Здесь появятся пропажи адаптера, ошибки трекеров и отданные копии.")}</p>
      ) : (
        <ol className="journal">
          {list.map((e, i) => {
            const body = (
              <>
                <i className={`jd jd-${eventTone(e)}`} aria-hidden="true" />
                <time>{clock(e.at_unix)}</time>
                <span title={e.text}>
                  {e.name && <b>{e.name}</b>}
                  {e.name ? " — " : ""}
                  {eventText(e)}
                </span>
              </>
            );
            const hash = e.info_hash;
            return (
              <li key={`${e.at_unix}-${i}`}>
                {hash && kindOf(hash) === mode ? (
                  <button type="button" className="j-item" onClick={() => select(hash)} title={L("Show in the list", "Показать в списке")}>
                    {body}
                  </button>
                ) : (
                  <div className="j-item">{body}</div>
                )}
              </li>
            );
          })}
        </ol>
      )}
    </Card>
  );
}

function AirSide() {
  const api = getApi();
  const daily = useStore((s) => s.daily);
  const settings = useStore((s) => s.snap?.settings);
  const mode = settings?.speed_mode ?? "full";
  return (
    <>
      <Card title={L("Upload by day", "Отдача по дням")} aside={L("16 weeks", "16 недель")}>
        <Heatmap days={daily} field="up" />
      </Card>
      <Card title={L("Upload speed", "Скорость отдачи")}>
        <Segmented
          label={L("Upload speed", "Скорость отдачи")}
          value={mode}
          onChange={(m) => act(L("Couldn't change the speed", "Не удалось сменить скорость"), () => api.setSpeedMode(m))}
          options={[
            { value: "full", label: <><Icon g={G.speedHigh} /> {L("Full", "Полная")}</> },
            { value: "quiet", label: <><Icon g={G.speedLow} /> {L("Quiet", "Тихо")}</> },
          ]}
        />
        <p className="cs">
          {mode === "full"
            ? L("Sending as fast as the adapter allows.", "Отдаём сколько пропускает адаптер.")
            : L(
                `At most ${speed(settings?.quiet_upload_bps ?? 0)} in total, so the network stays free for games and calls.`,
                `Не больше ${speed(settings?.quiet_upload_bps ?? 0)} на всё — сеть остаётся свободной для игр и звонков.`,
              )}
        </p>
      </Card>
      <Journal mode="air" />
    </>
  );
}

const after = (): { value: AfterDone; label: React.ReactNode; title: string }[] => [
  { value: "nothing", label: L("Nothing", "Ничего"), title: L("Leave the computer as it is", "Оставить компьютер как есть") },
  { value: "sleep", label: <><Icon g={G.moon} /> {L("Sleep", "Сон")}</>, title: L("Put the computer to sleep", "Перевести компьютер в сон") },
  { value: "shutdown", label: <><Icon g={G.power} /> {L("Shut down", "Выключить")}</>, title: L("Shut the computer down", "Выключить компьютер") },
];

const ratios = () => [1, 1.5, 2, 3, null].map((v) => ({ v, l: ratioLabel(v) }));

function Library({ done }: { done: Torrent[] }) {
  const api = getApi();
  const openDetails = useStore((s) => s.openDetails);
  const latest = [...done].sort((a, b) => (b.finished_unix ?? 0) - (a.finished_unix ?? 0)).slice(0, 3);
  if (latest.length === 0) return <p className="cs">{L("Finished downloads show up here; one click opens the folder.", "Скачанное появится здесь — открыть папку в один клик.")}</p>;
  return (
    <div className="tiles">
      {latest.map((t) => (
        <button
          key={t.info_hash}
          className={`tile tile-${t.content}`}
          onClick={() => act(L("Couldn't open the folder", "Не удалось открыть папку"), () => api.reveal(t.folder))}
          onContextMenu={(e) => {
            e.preventDefault();
            openDetails(t.info_hash);
          }}
          title={`${t.name}\n${bytes(t.selected_bytes)} · ${t.finished_unix ? ago(t.finished_unix) : ""}\n${L("Open folder", "Открыть папку")}`}
        >
          <Icon g={contentGlyph[t.content]} className="tile-i" />
          <span className="tile-n">{t.name}</span>
          <span className="tile-s">{bytes(t.selected_bytes)}</span>
        </button>
      ))}
    </div>
  );
}

function IntakeSide() {
  const api = getApi();
  const app = useStore((s) => s.app);
  const setApp = useStore((s) => s.setApp);
  const snap = useStore((s) => s.snap);
  const settings = snap?.settings;
  const list = torrentsOf(snap, "intake");
  const done = list.filter((t) => t.finished);
  const waiting = list.filter((t) => ["downloading", "queued", "checking"].includes(t.state)).length;
  const n = settings?.max_active_downloads ?? 3;
  return (
    <>
      <Card title={L("When done", "После завершения")} aside={waiting ? L(`${waiting} to go`, `ждём ещё ${waiting}`) : L("all downloaded", "всё скачано")}>
        <Segmented
          label={L("When all downloads are done", "После завершения всех загрузок")}
          value={app?.after_done ?? "nothing"}
          onChange={(after_done) => {
            if (!app) return;
            const next = { ...app, after_done };
            setApp(next);
            act(L("Couldn't save the setting", "Не удалось сохранить настройку"), () => api.setAppSettings(next));
          }}
          options={after()}
        />
        <p className="cs">
          {app?.after_done === "sleep"
            ? L(
                "When the whole queue is downloaded, the computer goes to sleep. You get a minute's notice to cancel.",
                "Когда всё в очереди скачается, компьютер уснёт. За минуту до этого покажем, чтобы можно было отменить.",
              )
            : app?.after_done === "shutdown"
              ? L(
                  "When the whole queue is downloaded, the computer shuts down. You get a minute's notice to cancel.",
                  "Когда всё в очереди скачается, компьютер выключится. За минуту до этого покажем, чтобы можно было отменить.",
                )
              : L("When everything is downloaded, BoltTorrent keeps seeding up to the ratio limit.", "Когда всё скачается, BoltTorrent продолжит раздавать до предела.")}
        </p>
      </Card>
      <Card title={L("Queue", "Очередь")}>
        <div className="kv">
          <span>{L("Downloads at once", "Качать одновременно")}</span>
          <div className="stepper">
            <IconButton g={G.minimize} label={L("Fewer", "Меньше")} disabled={n <= 1} onClick={() => act(L("Couldn't change the queue", "Не удалось изменить очередь"), () => api.setMaxActive(n - 1))} />
            <b>{n}</b>
            <IconButton g={G.add} label={L("More", "Больше")} disabled={n >= 10} onClick={() => act(L("Couldn't change the queue", "Не удалось изменить очередь"), () => api.setMaxActive(n + 1))} />
          </div>
        </div>
        <label className="kv">
          <span>{L("Seed up to", "Раздавать до")}</span>
          <select
            className="select"
            value={settings?.default_ratio_limit == null ? "" : String(settings.default_ratio_limit)}
            onChange={(e) =>
              act(L("Couldn't change the ratio limit", "Не удалось сменить предел раздачи"), () =>
                api.setDefaultRatio(e.target.value ? Number(e.target.value) : null),
              )
            }
          >
            {ratios().map((r) => (
              <option key={r.l} value={r.v == null ? "" : String(r.v)}>
                {r.l}
              </option>
            ))}
          </select>
        </label>
        <p className="cs">
          {L(
            "After a download, BoltTorrent seeds until it has sent this much. Applies to new downloads; change it for one in its Details.",
            "После загрузки раздаём, пока не отдадим столько. Для новых загрузок; у каждой меняется в «Подробнее».",
          )}
        </p>
      </Card>
      <Card title={L("Done", "Готово")} aside={done.length ? `${done.length} · ${bytes(done.reduce((a, t) => a + t.selected_bytes, 0))}` : undefined}>
        <Library done={done} />
      </Card>
    </>
  );
}

export function Side() {
  const mode = useStore((s) => s.mode);
  return <aside className="rcol">{mode === "air" ? <AirSide /> : <IntakeSide />}</aside>;
}

export const ratioLabel = (r: number | null) => (r == null ? L("no limit", "без предела") : ratio(r));
