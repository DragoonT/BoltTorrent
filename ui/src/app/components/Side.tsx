import type { AfterDone, Kind, Torrent } from "../api/types";
import { ago, bytes, clock, ratio, speed } from "../format";
import { contentGlyph, eventFor, eventTone, humanError } from "../present";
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
    <Card title="Журнал" aside={list.length ? ago(list[0].at_unix) : undefined} className="card-grow">
      {list.length === 0 ? (
        <p className="cs">Здесь появятся пропажи адаптера, ошибки трекеров и отданные копии.</p>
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
                  {humanError(e.text)}
                </span>
              </>
            );
            const hash = e.info_hash;
            return (
              <li key={`${e.at_unix}-${i}`}>
                {hash && kindOf(hash) === mode ? (
                  <button type="button" className="j-item" onClick={() => select(hash)} title="Показать в списке">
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
      <Card title="Отдача по дням" aside="16 недель">
        <Heatmap days={daily} field="up" />
      </Card>
      <Card title="Скорость отдачи">
        <Segmented
          label="Скорость отдачи"
          value={mode}
          onChange={(m) => act("Не удалось сменить скорость", () => api.setSpeedMode(m))}
          options={[
            { value: "full", label: <><Icon g={G.speedHigh} /> Полная</> },
            { value: "quiet", label: <><Icon g={G.speedLow} /> Тихо</> },
          ]}
        />
        <p className="cs">
          {mode === "full"
            ? "Отдаём сколько пропускает адаптер."
            : `Не больше ${speed(settings?.quiet_upload_bps ?? 0)} на всё — сеть остаётся свободной для игр и звонков.`}
        </p>
      </Card>
      <Journal mode="air" />
    </>
  );
}

const AFTER: { value: AfterDone; label: React.ReactNode; title: string }[] = [
  { value: "nothing", label: "Ничего", title: "Оставить компьютер как есть" },
  { value: "sleep", label: <><Icon g={G.moon} /> Сон</>, title: "Перевести компьютер в сон" },
  { value: "shutdown", label: <><Icon g={G.power} /> Выключить</>, title: "Выключить компьютер" },
];

const RATIOS: { v: number | null; l: string }[] = [
  { v: 1, l: "1,0×" },
  { v: 1.5, l: "1,5×" },
  { v: 2, l: "2,0×" },
  { v: 3, l: "3,0×" },
  { v: null, l: "без предела" },
];

function Library({ done }: { done: Torrent[] }) {
  const api = getApi();
  const openDetails = useStore((s) => s.openDetails);
  const latest = [...done].sort((a, b) => (b.finished_unix ?? 0) - (a.finished_unix ?? 0)).slice(0, 3);
  if (latest.length === 0) return <p className="cs">Скачанное появится здесь — открыть папку в один клик.</p>;
  return (
    <div className="tiles">
      {latest.map((t) => (
        <button
          key={t.info_hash}
          className={`tile tile-${t.content}`}
          onClick={() => act("Не удалось открыть папку", () => api.reveal(t.folder))}
          onContextMenu={(e) => {
            e.preventDefault();
            openDetails(t.info_hash);
          }}
          title={`${t.name}\n${bytes(t.selected_bytes)} · ${t.finished_unix ? ago(t.finished_unix) : ""}\nОткрыть папку`}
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
      <Card title="После завершения" aside={waiting ? `ждём ещё ${waiting}` : "всё скачано"}>
        <Segmented
          label="После завершения всех загрузок"
          value={app?.after_done ?? "nothing"}
          onChange={(after_done) => {
            if (!app) return;
            const next = { ...app, after_done };
            setApp(next);
            act("Не удалось сохранить настройку", () => api.setAppSettings(next));
          }}
          options={AFTER}
        />
        <p className="cs">
          {app?.after_done === "sleep"
            ? "Когда всё в очереди скачается, компьютер уснёт. За минуту до этого покажем, чтобы можно было отменить."
            : app?.after_done === "shutdown"
              ? "Когда всё в очереди скачается, компьютер выключится. За минуту до этого покажем, чтобы можно было отменить."
              : "Когда всё скачается, BoltTorrent продолжит раздавать до предела."}
        </p>
      </Card>
      <Card title="Очередь">
        <div className="kv">
          <span>Качать одновременно</span>
          <div className="stepper">
            <IconButton g={G.minimize} label="Меньше" disabled={n <= 1} onClick={() => act("Не удалось изменить очередь", () => api.setMaxActive(n - 1))} />
            <b>{n}</b>
            <IconButton g={G.add} label="Больше" disabled={n >= 10} onClick={() => act("Не удалось изменить очередь", () => api.setMaxActive(n + 1))} />
          </div>
        </div>
        <label className="kv">
          <span>Раздавать до</span>
          <select
            className="select"
            value={settings?.default_ratio_limit == null ? "" : String(settings.default_ratio_limit)}
            onChange={(e) =>
              act("Не удалось сменить предел раздачи", () =>
                api.setDefaultRatio(e.target.value ? Number(e.target.value) : null),
              )
            }
          >
            {RATIOS.map((r) => (
              <option key={r.l} value={r.v == null ? "" : String(r.v)}>
                {r.l}
              </option>
            ))}
          </select>
        </label>
        <p className="cs">После загрузки раздаём, пока не отдадим столько. Для новых загрузок; у каждой меняется в «Подробнее».</p>
      </Card>
      <Card title="Готово" aside={done.length ? `${done.length} · ${bytes(done.reduce((a, t) => a + t.selected_bytes, 0))}` : undefined}>
        <Library done={done} />
      </Card>
    </>
  );
}

export function Side() {
  const mode = useStore((s) => s.mode);
  return <aside className="rcol">{mode === "air" ? <AirSide /> : <IntakeSide />}</aside>;
}

export const ratioLabel = (r: number | null) => (r == null ? "без предела" : ratio(r));
