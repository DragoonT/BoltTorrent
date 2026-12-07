import { useEffect, useState } from "react";
import type { AppSettings, ThemePref } from "../api/types";
import { speed } from "../format";
import { L, lang, setLang, type Lang } from "../i18n";
import { act, getApi, useStore } from "../store";
import { Dialog } from "./Dialog";
import { Button, Check, G, IconButton, Segmented } from "./ui";

type Section = "general" | "speed" | "network" | "folders" | "access" | "logs" | "keys";

const sections = (): { key: Section; label: string }[] => [
  { key: "general", label: L("General", "Общие") },
  { key: "speed", label: L("Speed", "Скорость") },
  { key: "network", label: L("Network", "Сеть") },
  { key: "folders", label: L("Folders", "Папки") },
  { key: "access", label: L("Access", "Доступ") },
  { key: "logs", label: L("Log", "Журнал") },
  { key: "keys", label: L("Shortcuts", "Клавиши") },
];

/** A speed cap: "no limit" or a number of KiB/s, applied on Enter or when the field loses focus. */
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
      setError(L("Enter a whole number of KiB/s from 16 up, or leave it empty for no limit.", "Целое число КиБ/с от 16, или пусто — без предела."));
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
          placeholder={L("no limit", "без предела")}
          aria-invalid={!!error}
          aria-describedby={`${id}-h`}
          onChange={(e) => setText(e.target.value)}
          onBlur={save}
          onKeyDown={(e) => e.key === "Enter" && save()}
        />
        <span className="muted">{L("KiB/s", "КиБ/с")}</span>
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
              const f = await act(L("Couldn't open the folder picker", "Не удалось открыть выбор папки"), () => api.pickFolder(app.download_dir));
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
      </>
    );
  if (section === "network")
    body = (
      <>
        <div className="set-row">
          <div>
            <b>{L("Adapter", "Адаптер")}</b>
            <small>
              {link?.state === "up"
                ? `${link.adapter} · ${link.address}${link.listen_port ? L(" · port ", " · порт ") + link.listen_port : ""}`
                : L("not found right now", "сейчас не найден")}
              {L(
                ". Adapter name, port, DNS and connection timeouts are set in config.toml and apply after a restart.",
                ". Имя адаптера, порт, DNS и таймауты соединений — в config.toml, действуют после перезапуска.",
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
            onChange={(v) => act(L("Couldn't switch DHT on or off", "Не удалось переключить DHT"), () => api.setNetwork(v, settings.utp))}
            label={
              <span className="set-check">
                <b>{L("DHT through the adapter", "DHT через адаптер")}</b>
                <small>
                  {L(
                    "Finds peers without a tracker and opens magnet links that have no tr=. Private trackers don't use it. The session restarts.",
                    "Находит пиров без трекера и открывает magnet-ссылки без tr=. Закрытые трекеры его не используют. Сессия перезапустится.",
                  )}
                </small>
              </span>
            }
          />
        </div>
        <div className="set-row">
          <Check
            checked={settings.utp}
            onChange={(v) => act(L("Couldn't switch uTP on or off", "Не удалось переключить uTP"), () => api.setNetwork(settings.dht, v))}
            label={
              <span className="set-check">
                <b>{L("uTP through the adapter", "uTP через адаптер")}</b>
                <small>
                  {L(
                    "Peer connections over UDP in addition to TCP. The session restarts.",
                    "Соединения с пирами по UDP в дополнение к TCP. Сессия перезапустится.",
                  )}
                </small>
              </span>
            }
          />
        </div>
        <p className="cs">
          {L(
            "The local network isn't used at all: local peer discovery (LSD), router port forwarding (UPnP), the media server for TVs and mDNS are off, because that traffic wouldn't go through the adapter.",
            "Локальная сеть не используется вовсе: поиск пиров в ней (LSD), проброс порта на роутере (UPnP), медиасервер для телевизоров и mDNS выключены, потому что этот трафик не пошёл бы через адаптер.",
          )}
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
                <b>{L("Watch a folder", "Следить за папкой")}</b>
                <small>
                  {L(
                    "Each new .torrent in it is added to Intake and starts downloading to the download folder. The file is renamed to .added.",
                    "Каждый новый .torrent в ней сам добавится в Приёмную и начнёт качаться в папку загрузок. Файл переименуется в .added.",
                  )}
                </small>
              </span>
            }
          />
        </div>
        <div className="set-row">
          <div>
            <b>{L("Folder for .torrent files", "Папка для .torrent")}</b>
            <small>{app.watch_dir || L("not chosen", "не выбрана")}</small>
          </div>
          <Button
            size="sm"
            icon={G.folder}
            onClick={async () => {
              const f = await act(L("Couldn't open the folder picker", "Не удалось открыть выбор папки"), () => api.pickFolder(app.watch_dir || null));
              if (f) save({ ...app, watch_dir: f });
            }}
          >
            {L("Choose…", "Выбрать…")}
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
    <Dialog open={open} onClose={() => openSettings(false)} title={L("Settings", "Настройки")} width={760}>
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
