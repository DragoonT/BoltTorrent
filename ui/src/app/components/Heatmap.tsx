import { useState } from "react";
import type { DayTotal } from "../api/types";
import { bytes, day, weekdayShort } from "../format";
import { L } from "../i18n";

const WEEKS = 16;

/** Upload per day for the last 16 weeks, a column per week, Monday on top. */
export function Heatmap({ days, field }: { days: DayTotal[]; field: "up" | "down" }) {
  const [tip, setTip] = useState<{ x: number; y: number; text: string } | null>(null);
  // keyboard: the active day; arrows move it, the tip and a live region say its value
  const [active, setActive] = useState<number | null>(null);
  const byDate = new Map(days.map((d) => [d.date, d[field]]));
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  // the last column ends with this week's Sunday; days after today are left empty
  const dow = (today.getDay() + 6) % 7; // Monday = 0
  const first = new Date(today);
  first.setDate(today.getDate() - dow - (WEEKS - 1) * 7);

  const cells: { date: Date; v: number | null }[] = [];
  for (let i = 0; i < WEEKS * 7; i++) {
    const d = new Date(first);
    d.setDate(first.getDate() + i);
    const key = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
    cells.push({ date: d, v: d > today ? null : (byDate.get(key) ?? 0) });
  }
  const vals = cells.map((c) => c.v ?? 0).filter((v) => v > 0).sort((a, b) => a - b);
  const q = (p: number) => vals[Math.min(vals.length - 1, Math.floor(p * vals.length))] ?? 0;
  const steps = [q(0.25), q(0.5), q(0.8)];
  const level = (v: number) => (v <= 0 ? 0 : v <= steps[0] ? 1 : v <= steps[1] ? 2 : v <= steps[2] ? 3 : 4);

  const total = cells.reduce((a, c) => a + (c.v ?? 0), 0);
  const best = cells.reduce((a, c) => ((c.v ?? 0) > (a.v ?? 0) ? c : a), cells[0]);

  return (
    <div className="heat-w">
      <div className="heat-m" aria-hidden="true">
        {[weekdayShort(1), "", weekdayShort(3), "", weekdayShort(5), "", ""].map((d, i) => (
          <span key={i}>{d}</span>
        ))}
      </div>
      <div
        className="heat"
        role="group"
        tabIndex={0}
        aria-label={L(
          `${bytes(total)} ${field === "up" ? "sent" : "received"} in 16 weeks. Arrow keys move by day`,
          `За 16 недель ${field === "up" ? "отдано" : "получено"} ${bytes(total)}. Стрелки — по дням`,
        )}
        onMouseLeave={() => setTip(null)}
        onBlur={() => {
          setActive(null);
          setTip(null);
        }}
        onKeyDown={(e) => {
          const last = cells.reduce((at, c, i) => (c.v != null ? i : at), 0);
          const cur = active ?? last;
          const step = e.key === "ArrowUp" ? -1 : e.key === "ArrowDown" ? 1 : e.key === "ArrowLeft" ? -7 : e.key === "ArrowRight" ? 7 : 0;
          if (!step) return;
          e.preventDefault();
          const n = Math.max(0, Math.min(last, cur + step));
          setActive(n);
          const el = (e.currentTarget.children[n] as HTMLElement) ?? null;
          const c = cells[n];
          if (el && c.v != null) setTip({ x: el.offsetLeft + 5, y: el.offsetTop, text: `${day(c.date)} — ${bytes(c.v)}` });
        }}
      >
        {cells.map((c, i) => (
          <i
            key={i}
            className={`${c.v == null ? "heat-x" : `heat-${level(c.v)}`}${i === active ? " heat-on" : ""}`}
            onMouseEnter={(e) => {
              if (c.v == null) return setTip(null);
              const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
              const p = (e.currentTarget.parentElement as HTMLElement).getBoundingClientRect();
              setTip({ x: r.left - p.left + 5, y: r.top - p.top, text: `${day(c.date)} — ${bytes(c.v)}` });
            }}
          />
        ))}
        {tip && (
          <span className="heat-tip" style={{ left: tip.x, top: tip.y }} aria-hidden="true">
            {tip.text}
          </span>
        )}
        <span className="sr" role="status">
          {active != null && tip ? tip.text : ""}
        </span>
      </div>
      <div className="heat-f">
        <span>
          {L("total", "всего")} <b>{bytes(total)}</b>
        </span>
        {best?.v ? (
          <span>
            {L("best day", "лучший день")} — {day(best.date)}, {bytes(best.v)}
          </span>
        ) : null}
      </div>
    </div>
  );
}
