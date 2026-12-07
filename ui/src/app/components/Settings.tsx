import { useEffect, useState } from "react";
import type { AppSettings, ThemePref } from "../api/types";
import { speed } from "../format";
import { act, getApi, useStore } from "../store";
import { Dialog } from "./Dialog";
import { Button, Check, G, IconButton, Segmented } from "./ui";

type Section = "general" | "speed" | "network" | "folders" | "access" | "logs" | "keys";

const SECTIONS: { key: Section; label: string }[] = [
  { key: "general", label: "Общие" },
  { key: "speed", label: "Скорость" },
  { key: "network", label: "Сеть" },
  { key: "folders", label: "Папки" },
  { key: "access", label: "Доступ" },
  { key: "logs", label: "Журнал" },
  { key: "keys", label: "Клавиши" },
];

/** A speed cap: "без предела" or a number of KiB/s, applied on Enter or when the field loses focus. */
function Limit({ label, hint, value, onSave }: { label: string; hint: string; value: number | null; onSave: (v: number | null) => void }) {
  const [text, setText] = useState(value == null ? "" : String(value));
  const [error, setError] = useState<string | null>(null);
  useEffect(() => setText(value == null ? "" : String(value)), [value]);
  const id = `lim-${label}`;
  const save = () => {
    const t = text.trim();
    if (t === "") return value != null && onSave(null);
    const n = Number(t);
    if (!Number.isInteger(n) || n < 16 || n > 10_000_000) {
      setError("Целое число КиБ/с от 16, или пусто — без предела.");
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
        <small id={`${id}-h`}>{error ?? hint}</small>
      </div>
      <div className="lim">
        <input
          id={id}
          className={`input${error ? " bad" : ""}`}
          inputMode="numeric"
          value={text}
          placeholder="без предела"
          aria-invalid={!!error}
          aria-describedby={`${id}-h`}
          onChange={(e) => setText(e.target.value)}
          onBlur={save}
          onKeyDown={(e) => e.key === "Enter" && save()}
        />
        <span className="muted">КиБ/с</span>
      </div>
    </div>
  );
}

export function Settings() {
  const api = getApi();
  const open = useStore((s) => s.settingsOpen);
  const openSettings = useStore((s) => s.openSettings);
  const openLogs = useStore((s) => s.openLogs);
  const app = useStore((s) => s.app);
  const setApp = useStore((s) => s.setApp);
  const settings = useStore((s) => s.snap?.settings);
  const link = useStore((s) => s.snap?.link);
  // the demo opens a section from the address (#open=settings&section=network) for screenshots
  const [section, setSection] = useState<Section>(
    () => (api.demo ? (new URLSearchParams(location.hash.slice(1)).get("section") as Section | null) : null) ?? "general",
  );
  const [port, setPort] = useState("");
  useEffect(() => setPort(app ? String(app.api_port) : ""), [app]);
  if (!app || !settings) return null;
  const save = (next: AppSettings) => {
    setApp(next);
    act("Не удалось сохранить настройки", () => api.setAppSettings(next));
  };

  let body: React.ReactNode = null;
  if (section === "general")
    body = (
      <>
        <div className="set-row">
          <div>
            <b>Тема</b>
          </div>
          <Segmented<ThemePref>
            label="Тема"
            value={app.theme}
            onChange={(theme) => save({ ...app, theme })}
            options={[
              { value: "system", label: "Как в Windows" },
              { value: "dark", label: "Тёмная" },
              { value: "light", label: "Светлая" },
            ]}
          />
        </div>
        <div className="set-row">
          <div>
            <b>Папка загрузок</b>
            <small>{app.download_dir}</small>
          </div>
          <Button
            size="sm"
            icon={G.folder}
            onClick={async () => {
              const f = await act("Не удалось открыть выбор папки", () => api.pickFolder(app.download_dir));
              if (f) save({ ...app, download_dir: f });
            }}
          >
            Изменить…
          </Button>
        </div>
        <div className="set-row">
          <div>
            <b>Данные BoltTorrent</b>
            <small>{app.data_dir} — список, журнал событий, история по дням, копии .torrent</small>
          </div>
          <IconButton g={G.folder} label="Открыть папку данных" onClick={() => act("Не удалось открыть папку", () => api.reveal(app.data_dir))} />
        </div>
      </>
    );
  if (section === "speed")
    body = (
      <>
        <Limit
          label="Отдача в режиме «Полная»"
          hint="Пусто — без предела. Режим «Тихо» в Эфире всегда ограничивает отдачу своим значением."
          value={settings.upload_limit_kib}
          onSave={(v) => act("Не удалось сменить предел отдачи", () => api.setLimits(v, settings.download_limit_kib))}
        />
        <Limit
          label="Загрузка"
          hint="Пусто — без предела. Действует на все загрузки Приёмной сразу."
          value={settings.download_limit_kib}
          onSave={(v) => act("Не удалось сменить предел загрузки", () => api.setLimits(settings.upload_limit_kib, v))}
        />
        <div className="set-row">
          <div>
            <b>Режим «Тихо»</b>
            <small>
              Отдача не больше {speed(settings.quiet_upload_bps)}. Значение — quiet_upload_kib в config.toml.
            </small>
          </div>
        </div>
      </>
    );
  if (section === "network")
    body = (
      <>
        <div className="set-row">
          <div>
            <b>Адаптер</b>
            <small>
              {link?.state === "up"
                ? `${link.adapter} · ${link.address}${link.listen_port ? " · порт " + link.listen_port : ""}`
                : "сейчас не найден"}
              . Имя адаптера, порт, DNS и таймауты соединений — в config.toml, действуют после перезапуска.
            </small>
          </div>
          <Button size="sm" icon={G.document} onClick={() => act("Не удалось открыть config.toml", () => api.reveal(app.config_path))}>
            config.toml
          </Button>
        </div>
        <div className="set-row">
          <Check
            checked={settings.dht}
            onChange={(v) => act("Не удалось переключить DHT", () => api.setNetwork(v, settings.utp))}
            label={
              <span className="set-check">
                <b>DHT через адаптер</b>
                <small>Находит пиров без трекера и открывает magnet-ссылки без tr=. Закрытые трекеры его не используют. Сессия перезапустится.</small>
              </span>
            }
          />
        </div>
        <div className="set-row">
          <Check
            checked={settings.utp}
            onChange={(v) => act("Не удалось переключить uTP", () => api.setNetwork(settings.dht, v))}
            label={
              <span className="set-check">
                <b>uTP через адаптер</b>
                <small>Соединения с пирами по UDP в дополнение к TCP. Сессия перезапустится.</small>
              </span>
            }
          />
        </div>
        <p className="cs">
          Локальная сеть не используется вовсе: поиск пиров в ней (LSD), проброс порта на роутере (UPnP), медиасервер для
          телевизоров и mDNS выключены, потому что этот трафик не пошёл бы через адаптер.
        </p>
      </>
    );
  if (section === "folders")
    body = (
      <>
        <div className="set-row">
          <Check
            checked={app.watch_enabled}
            onChange={(watch_enabled) => save({ ...app, watch_enabled })}
            label={
              <span className="set-check">
                <b>Следить за папкой</b>
                <small>Каждый новый .torrent в ней сам добавится в Приёмную и начнёт качаться в папку загрузок. Файл переименуется в .added.</small>
              </span>
            }
          />
        </div>
        <div className="set-row">
          <div>
            <b>Папка для .torrent</b>
            <small>{app.watch_dir || "не выбрана"}</small>
          </div>
          <Button
            size="sm"
            icon={G.folder}
            onClick={async () => {
              const f = await act("Не удалось открыть выбор папки", () => api.pickFolder(app.watch_dir || null));
              if (f) save({ ...app, watch_dir: f });
            }}
          >
            Выбрать…
          </Button>
        </div>
      </>
    );
  if (section === "access")
    body = (
      <>
        <div className="set-row">
          <Check
            checked={app.api_enabled}
            onChange={(api_enabled) => save({ ...app, api_enabled })}
            label={
              <span className="set-check">
                <b>Локальный HTTP API</b>
                <small>
                  Как у rqbit: список и статистика, добавление, пауза, потоковые ссылки и плейлист для VLC, метрики для
                  Prometheus. Только на 127.0.0.1 — с других компьютеров недоступен.
                </small>
              </span>
            }
          />
        </div>
        <div className="set-row">
          <div>
            <label htmlFor="api-port">
              <b>Порт</b>
            </label>
            <small>{app.api_enabled ? `Адрес: http://127.0.0.1:${app.api_port}/` : "Включите API, чтобы открыть адрес."}</small>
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
              <b>Подробность журнала</b>
            </label>
            <small>Подробный журнал помогает разобраться с трекером или пиром, но быстро растёт.</small>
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
            <option value="error">только ошибки</option>
            <option value="warn">ошибки и предупреждения</option>
            <option value="info">обычный</option>
            <option value="debug">подробный</option>
            <option value="trace">всё подряд</option>
          </select>
        </div>
        <div className="set-row">
          <div>
            <b>Журнал программы</b>
            <small>Живой поток сообщений движка, как «Logs» в rqbit.</small>
          </div>
          <Button
            size="sm"
            icon={G.logs}
            onClick={() => {
              openSettings(false);
              openLogs(true);
            }}
          >
            Открыть журнал
          </Button>
        </div>
      </>
    );
  if (section === "keys")
    body = (
      <dl className="keys">
        <dt>Ctrl+1 / Ctrl+2</dt>
        <dd>Эфир / Приёмная</dd>
        <dt>Ctrl+O, Ctrl+V</dt>
        <dd>добавить .torrent, вставить magnet- или http-ссылку</dd>
        <dt>↑ ↓, Enter</dt>
        <dd>выбор, подробнее</dd>
        <dt>Shift+↑ ↓, Ctrl+A</dt>
        <dd>выбрать несколько, выбрать все</dd>
        <dt>Пробел, Del</dt>
        <dd>пауза, убрать</dd>
        <dt>Alt+↑ ↓</dt>
        <dd>порядок очереди</dd>
        <dt>Ctrl+F, Esc</dt>
        <dd>поиск, закрыть</dd>
        <dt>Ctrl+L</dt>
        <dd>журнал программы</dd>
        <dt>Tab на график, ← →, Shift</dt>
        <dd>время на графике, выделить промежуток</dd>
      </dl>
    );

  return (
    <Dialog open={open} onClose={() => openSettings(false)} title="Настройки" width={760}>
      <div className="set2">
        <nav className="set-nav" aria-label="Разделы настроек">
          {SECTIONS.map((s) => (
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
