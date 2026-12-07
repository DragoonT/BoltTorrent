import type { Kind } from "../api/types";
import { L } from "../i18n";
import { torrentsOf, useStore, getApi } from "../store";
import { G, Icon } from "./ui";

const modes = (): { kind: Kind; label: string; hint: string }[] => [
  { kind: "air", label: L("Air", "Эфир"), hint: L("Seed your own files (Ctrl+1)", "Раздача своих файлов (Ctrl+1)") },
  { kind: "intake", label: L("Intake", "Приёмная"), hint: L("Downloads (Ctrl+2)", "Загрузки (Ctrl+2)") },
];

function ModeSwitch() {
  const mode = useStore((s) => s.mode);
  const setMode = useStore((s) => s.setMode);
  const snap = useStore((s) => s.snap);
  return (
    <div
      className="mode"
      role="tablist"
      aria-label={L("Mode", "Режим")}
      onKeyDown={(e) => {
        if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
        const next: Kind = mode === "air" ? "intake" : "air";
        setMode(next);
        (e.currentTarget.querySelector(`.mode-${next}`) as HTMLElement | null)?.focus();
      }}
    >
      {modes().map((m) => {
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

function IntakePill() {
  const net = useStore((s) => s.snap?.intake_link);
  const settings = useStore((s) => s.snap?.settings);
  if (!net || net.state === "starting")
    return (
      <div className="pill pill-wait" title={net?.reason}>
        <Icon g={G.clock} />
        {L("Starting downloads…", "Запускаем загрузки…")}
      </div>
    );
  if (net.state === "error")
    return (
      <div className="pill pill-bad" title={net.reason} role="status">
        <Icon g={G.warning} />
        {L("Downloads stopped · see the log", "Загрузки остановлены · см. журнал")}
      </div>
    );
  const extras = [settings?.intake_dht && "DHT", settings?.intake_upnp && "UPnP", settings?.intake_lsd && "LSD"].filter(Boolean);
  const port = net.listen_port ? L(`, port ${net.listen_port}`, `, порт ${net.listen_port}`) : "";
  const tip = L(
    `Downloads use your regular internet connection, not the VPN${port}. They keep going when the adapter is gone.`,
    `Загрузки идут через обычный интернет, а не через VPN${port}. Без адаптера они не останавливаются.`,
  );
  return (
    <div className="pill pill-net" title={tip}>
      <Icon g={G.globe} />
      {L("Regular network", "Обычная сеть")}
      {extras.length ? ` · ${extras.join(" · ")}` : ""}
    </div>
  );
}

function NetPill() {
  const link = useStore((s) => s.snap?.link);
  const mode = useStore((s) => s.mode);
  if (mode === "intake") return <IntakePill />;
  if (!link || link.state === "starting")
    return (
      <div className="pill pill-wait" title={L("BoltTorrent is looking for the adapter", "BoltTorrent ищет адаптер")}>
        <Icon g={G.clock} />
        {L("Checking TorrentVPN…", "Проверяем TorrentVPN…")}
      </div>
    );
  if (link.state === "waiting")
    return (
      <div className="pill pill-bad" title={link.reason} role="status">
        <Icon g={G.warning} />
        {L("No adapter · traffic stopped", "Нет адаптера · обмен остановлен")}
      </div>
    );
  const where = `${link.address}${link.listen_port ? L(`, port ${link.listen_port}`, `, порт ${link.listen_port}`) : ""}`;
  const tip = L(
    `Air goes only through ${link.adapter} (${where}). If the adapter disappears, Air stops at once; downloads in Intake keep going.`,
    `Эфир идёт только через ${link.adapter} (${where}). Если адаптер пропадёт, Эфир сразу остановится, а загрузки в Приёмной продолжатся.`,
  );
  return (
    <div className="pill pill-ok" title={tip}>
      <Icon g={G.lock} />
      {L(`Only ${link.adapter} · kill switch`, `Только ${link.adapter} · killswitch`)}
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
          <span className="tb-demo" title={L("The window runs on demo data", "Окно работает на демонстрационных данных")}>
            {L("demo", "демо")}
          </span>
        )}
      </div>
      <ModeSwitch />
      <div className="tb-drag" data-tauri-drag-region />
      <NetPill />
      <button className="tb-tool" onClick={() => openSettings(true)} title={L("Settings (Ctrl+,)", "Настройки (Ctrl+,)")} aria-label={L("Settings", "Настройки")}>
        <Icon g={G.settings} />
      </button>
      <div className="caps">
        <button className="cap" onClick={() => api.windowMinimize()} aria-label={L("Minimize", "Свернуть")} title={L("Minimize", "Свернуть")}>
          <Icon g={G.minimize} />
        </button>
        <button
          className="cap"
          onClick={() => api.windowToggleMaximize()}
          aria-label={maximized ? L("Restore", "Восстановить") : L("Maximize", "Развернуть")}
          title={maximized ? L("Restore", "Восстановить") : L("Maximize", "Развернуть")}
        >
          <Icon g={maximized ? G.restore : G.maximize} />
        </button>
        <button className="cap cap-x" onClick={() => api.windowClose()} aria-label={L("Close", "Закрыть")} title={L("Close", "Закрыть")}>
          <Icon g={G.close} />
        </button>
      </div>
    </header>
  );
}
