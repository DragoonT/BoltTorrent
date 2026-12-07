import type { Kind } from "../api/types";
import { torrentsOf, useStore, getApi } from "../store";
import { G, Icon } from "./ui";

const MODES: { kind: Kind; label: string; hint: string }[] = [
  { kind: "air", label: "Эфир", hint: "Раздача своих файлов (Ctrl+1)" },
  { kind: "intake", label: "Приёмная", hint: "Загрузки (Ctrl+2)" },
];

function ModeSwitch() {
  const mode = useStore((s) => s.mode);
  const setMode = useStore((s) => s.setMode);
  const snap = useStore((s) => s.snap);
  return (
    <div
      className="mode"
      role="tablist"
      aria-label="Режим"
      onKeyDown={(e) => {
        if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
        const next: Kind = mode === "air" ? "intake" : "air";
        setMode(next);
        (e.currentTarget.querySelector(`.mode-${next}`) as HTMLElement | null)?.focus();
      }}
    >
      {MODES.map((m) => {
        const list = torrentsOf(snap, m.kind);
        const busy =
          m.kind === "air"
            ? list.filter((t) => t.up_bps > 0).length
            : list.filter((t) => t.state === "downloading").length;
        return (
          <button
            key={m.kind}
            role="tab"
            aria-selected={mode === m.kind}
            tabIndex={mode === m.kind ? 0 : -1}
            className={`mode-b mode-${m.kind}${mode === m.kind ? " on" : ""}`}
            title={m.hint}
            onClick={() => setMode(m.kind)}
          >
            <i className="mode-dot" aria-hidden="true" />
            {m.label}
            {busy > 0 && <span className="mode-n">{busy}</span>}
          </button>
        );
      })}
    </div>
  );
}

function NetPill() {
  const link = useStore((s) => s.snap?.link);
  const mode = useStore((s) => s.mode);
  if (!link || link.state === "starting")
    return (
      <div className="pill pill-wait" title="BoltTorrent ищет адаптер">
        <Icon g={G.clock} />
        Проверяем TorrentVPN…
      </div>
    );
  if (link.state === "waiting")
    return (
      <div className="pill pill-bad" title={link.reason} role="status">
        <Icon g={G.warning} />
        Нет адаптера · обмен остановлен
      </div>
    );
  const tip = `Весь обмен идёт только через ${link.adapter} (${link.address}${
    link.listen_port ? `, порт ${link.listen_port}` : ""
  }). Если адаптер пропадёт, BoltTorrent сразу всё остановит.`;
  return (
    <div className="pill pill-ok" title={tip}>
      <Icon g={G.lock} />
      {mode === "air" ? `Только ${link.adapter} · killswitch` : `${link.adapter} · общий для обеих вкладок`}
    </div>
  );
}

export function TitleBar() {
  const api = getApi();
  const maximized = useStore((s) => s.maximized);
  const openSettings = useStore((s) => s.openSettings);
  return (
    <header className="tb" data-tauri-drag-region>
      <div className="tb-brand" data-tauri-drag-region>
        <span className="tb-mark" aria-hidden="true">
          <Icon g={G.upload} />
        </span>
        <span className="tb-name" data-tauri-drag-region>
          BoltTorrent
        </span>
        {api.demo && (
          <span className="tb-demo" title="Окно работает на демонстрационных данных">
            демо
          </span>
        )}
      </div>
      <ModeSwitch />
      <div className="tb-drag" data-tauri-drag-region />
      <NetPill />
      <button className="tb-tool" onClick={() => openSettings(true)} title="Настройки (Ctrl+,)" aria-label="Настройки">
        <Icon g={G.settings} />
      </button>
      <div className="caps">
        <button className="cap" onClick={() => api.windowMinimize()} aria-label="Свернуть" title="Свернуть">
          <Icon g={G.minimize} />
        </button>
        <button
          className="cap"
          onClick={() => api.windowToggleMaximize()}
          aria-label={maximized ? "Восстановить" : "Развернуть"}
          title={maximized ? "Восстановить" : "Развернуть"}
        >
          <Icon g={maximized ? G.restore : G.maximize} />
        </button>
        <button className="cap cap-x" onClick={() => api.windowClose()} aria-label="Закрыть" title="Закрыть">
          <Icon g={G.close} />
        </button>
      </div>
    </header>
  );
}
