import { useEffect, useMemo, useRef, useState } from "react";
import type { LogLevel, LogLine } from "../api/types";
import { L } from "../i18n";
import { getApi, useStore } from "../store";
import { Dialog } from "./Dialog";
import { Button, G, Icon, Segmented } from "./ui";

const LEVELS: LogLevel[] = ["ERROR", "WARN", "INFO", "DEBUG", "TRACE"];
const levelNames = (): Record<LogLevel, string> => ({
  ERROR: L("error", "ошибка"),
  WARN: L("warning", "внимание"),
  INFO: L("info", "инфо"),
  DEBUG: L("debug", "отладка"),
  TRACE: L("trace", "трасса"),
});

function time(ms: number) {
  const d = new Date(ms);
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}:${String(d.getSeconds()).padStart(2, "0")}`;
}

/** The engine's own log, live, like the "Logs" view of rqbit. */
export function Logs() {
  const api = getApi();
  const open = useStore((s) => s.logsOpen);
  const openLogs = useStore((s) => s.openLogs);
  const toast = useStore((s) => s.toast);
  const [lines, setLines] = useState<LogLine[]>([]);
  const [min, setMin] = useState<"ERROR" | "WARN" | "INFO" | "DEBUG">("INFO");
  const [q, setQ] = useState("");
  const [paused, setPaused] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const pausedRef = useRef(paused);
  pausedRef.current = paused;

  useEffect(() => {
    if (!open) return;
    let stop = false;
    api.logs().then((l) => !stop && setLines(l.slice(-2000)), () => {});
    const off = api.onLog((add) => {
      if (stop || pausedRef.current) return;
      setLines((cur) => [...cur, ...add].slice(-2000));
    });
    return () => {
      stop = true;
      off();
    };
  }, [open]); // eslint-disable-line react-hooks/exhaustive-deps

  const shown = useMemo(() => {
    const limit = LEVELS.indexOf(min);
    const needle = q.trim().toLowerCase();
    return lines.filter(
      (l) => LEVELS.indexOf(l.level) <= limit && (!needle || l.text.toLowerCase().includes(needle) || l.target.includes(needle)),
    );
  }, [lines, min, q]);

  // stick to the bottom unless the reader scrolled up
  useEffect(() => {
    const el = box.current;
    if (el && el.scrollHeight - el.scrollTop - el.clientHeight < 80) el.scrollTop = el.scrollHeight;
  }, [shown]);

  const names = levelNames();
  return (
    <Dialog
      open={open}
      onClose={() => openLogs(false)}
      width={980}
      title={L("App log", "Журнал программы")}
      sub={L(
        "Engine messages, live. Set the detail level in Settings → Log.",
        "Сообщения движка вживую. Подробность меняется в настройках, раздел «Журнал».",
      )}
      footer={
        <>
          <span className="g-sum">
            {L(`${shown.length} of ${lines.length}`, `${shown.length} из ${lines.length}`)}
          </span>
          <Button
            icon={G.copy}
            onClick={() =>
              navigator.clipboard
                .writeText(shown.map((l) => `${time(l.at_ms)} ${l.level} ${l.target}: ${l.text}`).join("\n"))
                .then(() => toast(L("Log copied", "Журнал скопирован"), "ok"))
            }
          >
            {L("Copy", "Скопировать")}
          </Button>
          <Button onClick={() => openLogs(false)}>{L("Close", "Закрыть")}</Button>
        </>
      }
    >
      <div className="logs-bar">
        <Segmented
          label={L("Show", "Что показывать")}
          className="seg-sm"
          value={min}
          onChange={setMin}
          options={[
            { value: "ERROR", label: L("Errors", "Ошибки") },
            { value: "WARN", label: L("+ warnings", "+ внимание") },
            { value: "INFO", label: L("+ info", "+ инфо") },
            { value: "DEBUG", label: L("All", "Всё") },
          ]}
        />
        <label className="search">
          <Icon g={G.search} />
          <span className="sr">{L("Search the log", "Найти в журнале")}</span>
          <input value={q} placeholder={L("Search", "Найти")} onChange={(e) => setQ(e.target.value)} />
        </label>
        <div className="sp" />
        <Button size="sm" icon={paused ? G.play : G.pause} onClick={() => setPaused(!paused)}>
          {paused ? L("Resume", "Продолжить") : L("Pause stream", "Остановить поток")}
        </Button>
      </div>
      <div className="logs" ref={box} role="log" aria-live="off" tabIndex={0}>
        {shown.length === 0 ? (
          <p className="cs">{L("No messages match this filter.", "Сообщений с таким фильтром нет.")}</p>
        ) : (
          shown.map((l, i) => (
            <div key={`${l.at_ms}-${i}`} className={`lg lg-${l.level.toLowerCase()}`}>
              <time>{time(l.at_ms)}</time>
              <span className="lg-l">{names[l.level]}</span>
              <span className="lg-t">{l.target}</span>
              <span className="lg-x">{l.text}</span>
            </div>
          ))
        )}
      </div>
    </Dialog>
  );
}
