import { useEffect, useState } from "react";
import type { SessionStats } from "../api/types";
import { bytes, duration, speed } from "../format";
import { L } from "../i18n";
import { getApi, useStore } from "../store";
import { G, Icon } from "./ui";

/** The session at a glance, like rqbit's footer: speeds, peers, connections, uptime. */
export function StatusBar() {
  const api = getApi();
  const snap = useStore((s) => s.snap);
  const openLogs = useStore((s) => s.openLogs);
  const [stats, setStats] = useState<SessionStats | null>(null);
  useEffect(() => {
    let stop = false;
    const load = () => api.sessionStats().then((s) => !stop && setStats(s), () => {});
    load();
    const id = setInterval(load, 2000);
    return () => {
      stop = true;
      clearInterval(id);
    };
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
  const up = snap?.link.state === "up";
  const kib = (n: number) => L(`${n} KiB/s`, `${n} КиБ/с`);
  const conn = (c: { attempts: number; successes: number }) => (c.attempts ? L(`${c.successes} of ${c.attempts}`, `${c.successes} из ${c.attempts}`) : "—");
  return (
    <footer className="sbar">
      <span title={L("Download now", "Приём сейчас")}>
        <Icon g={G.down} /> {speed(snap?.down_bps ?? 0)}
      </span>
      <span title={L("Upload now", "Отдача сейчас")}>
        <Icon g={G.up} /> {speed(snap?.up_bps ?? 0)}
      </span>
      {stats && (
        <>
          <span title={L(
              `Connected ${stats.peers_live}, connecting ${stats.peers_connecting}, waiting ${stats.peers_queued}, dropped ${stats.peers_dead}, known ${stats.peers_seen}`,
              `Подключены ${stats.peers_live}, подключаются ${stats.peers_connecting}, ждут ${stats.peers_queued}, отвалились ${stats.peers_dead}, известны ${stats.peers_seen}`,
            )}>
            {L("peers", "пиры")} {stats.peers_live}
            {stats.peers_connecting ? L(` · connecting ${stats.peers_connecting}`, ` · подключаются ${stats.peers_connecting}`) : ""}
          </span>
          <span className="sb-opt" title={L("Successful connections out of attempts", "Удачные соединения из попыток")}>
            TCP {conn(stats.tcp)}
            {snap?.settings.utp ? ` · uTP ${conn(stats.utp)}` : ""}
          </span>
          <span className="sb-opt" title={L("DHT nodes in the table", "Узлы DHT в таблице")}>
            {stats.dht ? L(`DHT ${stats.dht.nodes} nodes`, `DHT ${stats.dht.nodes} узлов`) : L("DHT off", "DHT выкл")}
          </span>
          <span className="sb-opt" title={L("During this session", "За время текущей сессии")}>
            {L("session", "за сессию")} ↓ {bytes(stats.downloaded_bytes)} ↑ {bytes(stats.uploaded_bytes)}
          </span>
          {up && (
            <span title={L("The session runs since the adapter last came up", "Сессия идёт с последнего появления адаптера")}>
              {L("up", "сессия")} {duration(stats.uptime_secs)}
            </span>
          )}
        </>
      )}
      <div className="sp" />
      {(snap?.settings.download_limit_kib != null || snap?.settings.upload_limit_kib != null || snap?.settings.speed_mode === "quiet") && (
        <span className="sbar-lim sb-opt" title={L("Speed limits are in Settings, under Speed", "Пределы скорости — в настройках, раздел «Скорость»")}>
          {L("limits", "пределы")}: ↓ {snap?.settings.download_limit_kib != null ? kib(snap.settings.download_limit_kib) : L("none", "нет")} · ↑{" "}
          {snap?.settings.speed_mode === "quiet"
            ? L(`quiet, ${speed(snap.settings.quiet_upload_bps)}`, `тихо, ${speed(snap.settings.quiet_upload_bps)}`)
            : snap?.settings.upload_limit_kib != null
              ? kib(snap.settings.upload_limit_kib)
              : L("none", "нет")}
        </span>
      )}
      <button type="button" className="sbar-b" onClick={() => openLogs(true)} title={L("App log (Ctrl+L)", "Журнал программы (Ctrl+L)")}>
        <Icon g={G.logs} /> {L("Log", "Журнал")}
      </button>
    </footer>
  );
}
