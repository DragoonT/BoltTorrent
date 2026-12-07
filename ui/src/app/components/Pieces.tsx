// The map of pieces we have. Drawing follows rqbit's PiecesCanvas (runs of present pieces, MSB
// first); it reads BoltTorrent's colors and is sharp on high-DPI screens.

import { useEffect, useRef, useState } from "react";
import type { Haves } from "../api/types";
import { L } from "../i18n";
import { getApi } from "../store";

const HEIGHT = 18;

export function Pieces({ hash, refreshMs }: { hash: string; refreshMs: number }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const [haves, setHaves] = useState<Haves | null>(null);
  const [failed, setFailed] = useState(false);
  const [width, setWidth] = useState(0);

  useEffect(() => {
    let stop = false;
    const load = () =>
      getApi()
        .haves(hash)
        .then(
          (h) => !stop && (setHaves(h), setFailed(false)),
          () => !stop && setFailed(true),
        );
    load();
    const id = setInterval(load, refreshMs);
    return () => {
      stop = true;
      clearInterval(id);
    };
  }, [hash, refreshMs]);

  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setWidth(el.clientWidth));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  useEffect(() => {
    const c = canvas.current;
    if (!c || !haves || !width) return;
    const dpr = window.devicePixelRatio || 1;
    c.width = Math.round(width * dpr);
    c.height = Math.round(HEIGHT * dpr);
    const ctx = c.getContext("2d");
    if (!ctx) return;
    ctx.scale(dpr, dpr);
    const css = getComputedStyle(c);
    ctx.fillStyle = css.getPropertyValue("--piece-miss").trim() || "#2a3036";
    ctx.fillRect(0, 0, width, HEIGHT);
    ctx.fillStyle = css.getPropertyValue("--piece-have").trim() || "#4ade80";
    const has = (i: number) => ((haves.bits[i >> 3] >> (7 - (i & 7))) & 1) === 1;
    const step = width / haves.pieces;
    let run = -1;
    for (let i = 0; i <= haves.pieces; i++) {
      const on = i < haves.pieces && has(i);
      if (on && run < 0) run = i;
      if (!on && run >= 0) {
        ctx.fillRect(run * step, 0, Math.max(1, (i - run) * step), HEIGHT);
        run = -1;
      }
    }
  }, [haves, width]);

  const count = haves ? Array.from({ length: haves.pieces }, (_, i) => (haves.bits[i >> 3] >> (7 - (i & 7))) & 1).reduce((a: number, b) => a + b, 0) : 0;
  return (
    <div className="pieces" ref={box}>
      {failed && !haves ? (
        <div className="cs">{L("The piece map appears once the files are checked.", "Карта кусков появится после проверки файлов.")}</div>
      ) : (
        <>
          <canvas ref={canvas} style={{ height: HEIGHT }} aria-label={L("Piece map", "Карта кусков")} />
          {haves && (
            <div className="pieces-f">
              {L(`${count} of ${haves.pieces} pieces present`, `есть ${count} из ${haves.pieces} кусков`)}
            </div>
          )}
        </>
      )}
    </div>
  );
}
