import { useEffect, useState } from "react";
import type { SessionStats } from "../api/types";
import { bytes, duration, speed } from "../format";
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
  const conn = (c: { attempts: number; successes: number }) => (c.attempts ? `${c.successes} из ${c.attempts}` : "—");
  return (
    <footer className="sbar">
      <span title="Приём сейчас">
        <Icon g={G.down} /> {speed(snap?.down_bps ?? 0)}
      </span>
      <span title="Отдача сейчас">
        <Icon g={G.up} /> {speed(snap?.up_bps ?? 0)}
      </span>
      {stats && (
        <>
          <span title={`Подключены ${stats.peers_live}, подключаются ${stats.peers_connecting}, ждут ${stats.peers_queued}, отвалились ${stats.peers_dead}, известны ${stats.peers_seen}`}>
            пиры {stats.peers_live}
            {stats.peers_connecting ? ` · подключаются ${stats.peers_connecting}` : ""}
          </span>
          <span className="sb-opt" title="Удачные соединения из попыток">
            TCP {conn(stats.tcp)}
            {snap?.settings.utp ? ` · uTP ${conn(stats.utp)}` : ""}
          </span>
          <span className="sb-opt" title="Узлы DHT в таблице">{stats.dht ? `DHT ${stats.dht.nodes} узлов` : "DHT выкл"}</span>
          <span className="sb-opt" title="За время текущей сессии">
            за сессию ↓ {bytes(stats.downloaded_bytes)} ↑ {bytes(stats.uploaded_bytes)}
          </span>
          {up && <span title="Сессия идёт с последнего появления адаптера">сессия {duration(stats.uptime_secs)}</span>}
        </>
      )}
      <div className="sp" />
      {(snap?.settings.download_limit_kib != null || snap?.settings.upload_limit_kib != null || snap?.settings.speed_mode === "quiet") && (
        <span className="sbar-lim sb-opt" title="Пределы скорости — в настройках, раздел «Скорость»">
          пределы: ↓ {snap?.settings.download_limit_kib != null ? `${snap.settings.download_limit_kib} КиБ/с` : "нет"} · ↑{" "}
          {snap?.settings.speed_mode === "quiet"
            ? `тихо, ${speed(snap.settings.quiet_upload_bps)}`
            : snap?.settings.upload_limit_kib != null
              ? `${snap.settings.upload_limit_kib} КиБ/с`
              : "нет"}
        </span>
      )}
      <button type="button" className="sbar-b" onClick={() => openLogs(true)} title="Журнал программы (Ctrl+L)">
        <Icon g={G.logs} /> Журнал
      </button>
    </footer>
  );
}
