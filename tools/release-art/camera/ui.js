// BoltTorrent's interface drawn again by hand: every line, letter and icon is a vector here, no screenshot anywhere.
// One unit is one logical pixel of the program. Colours are those of theme.rs (Tablo, dark), a hair lighter for the lens.
"use strict";

const P = {
  bg: "#0c0c0e", bg2: "#141417", card: "#1a1a1e", card2: "#232328", menu: "#1d1d21", line: "#232327", line2: "#36363c",
  text: "#f2f2f3", text2: "#a2a2aa", text3: "#86868d", faint: "#6c6c74", lime: "#e4f21a", lamp: "#b4bf0f", ink: "#0b0c00",   // lamp: the lemon of large things, or their words drown in its light
 
  red: "#ff6159", amber: "#ffb224", miss: "#2c2c32", sel: "#1f2018", white: "#ffffff",
};

// ---- time --------------------------------------------------------------------------------------
const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const lerp = (a, b, k) => a + (b - a) * k;
const seg = (t, a, b) => clamp((t - a) / (b - a));
const smooth = x => { x = clamp(x); return x * x * x * (x * (6 * x - 15) + 10); };
const out = x => 1 - Math.pow(1 - clamp(x), 3.2);
const inout = (t, a, b) => smooth(seg(t, a, b));
const outs = (t, a, b) => out(seg(t, a, b));
// A spring let go at 0 that arrives at 1. f: swings a second, z: how soon it calms down.
function spring(t, f = 2.2, z = .72) {
  if (t <= 0) return 0;
  const w = 2 * Math.PI * f, wd = w * Math.sqrt(1 - z * z);
  return 1 - Math.exp(-z * w * t) * (Math.cos(wd * t) + (z * w / wd) * Math.sin(wd * t));
}
// A meter that is read about once a second: it holds a number, then rolls to the next one.
const meter = (t, f, every = .95) => { const n = Math.floor(t / every); return lerp(f((n - 1) * every), f(n * every), smooth(seg(t / every - n, 0, .34))); };
const hash = n => { const s = Math.sin(n * 127.1 + 311.7) * 43758.5453; return s - Math.floor(s); };

// ---- colour ------------------------------------------------------------------------------------
const hexOf = new Map();
function rgb(c) {
  if (Array.isArray(c)) return c;
  if (!hexOf.has(c)) hexOf.set(c, [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16)));
  return hexOf.get(c);
}
const mix = (a, b, k) => { a = rgb(a); b = rgb(b); k = clamp(k); return a.map((v, i) => v + (b[i] - v) * k); };
const css = (c, a = 1) => { c = rgb(c); return `rgba(${c.map(v => v.toFixed(1)).join(",")},${clamp(a).toFixed(4)})`; };

// ---- icons: the program's own files ----------------------------------------------------------
const ICONS = new Map();
function parseIcon(name, svg) {
  const doc = new DOMParser().parseFromString(svg, "image/svg+xml"), parts = [];
  for (const p of doc.querySelectorAll("path")) {
    const at = n => { for (let e = p; e && e.getAttribute; e = e.parentNode) { const v = e.getAttribute(n); if (v !== null) return v; } return null; };
    parts.push({ d: new Path2D(p.getAttribute("d")), fill: (at("fill") || "") !== "none", rule: at("fill-rule") || "nonzero",
      stroke: at("stroke") && at("stroke") !== "none", w: parseFloat(at("stroke-width") || 2) });
  }
  ICONS.set(name, parts);
}

// ---- a sheet to draw on ------------------------------------------------------------------------
class Sheet {
  constructor(name, w, h, dens, o = {}) {
    Object.assign(this, { name, w, h, dens, r: 0, clear: false }, o);
    this.cv = document.createElement("canvas");
    this.cv.width = Math.round(w * dens); this.cv.height = Math.round(h * dens);
    this.g = this.cv.getContext("2d", { alpha: true });
    this.fresh = true;                 // drawn since the lens last took it
  }
  begin(bg) {
    const g = this.g;
    this.fresh = true;
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.globalAlpha = 1;
    if (!bg) g.clearRect(0, 0, this.cv.width, this.cv.height);
    else { g.fillStyle = css(bg); g.fillRect(0, 0, this.cv.width, this.cv.height); }
    g.setTransform(this.dens, 0, 0, this.dens, 0, 0);
    g.textRendering = "geometricPrecision"; g.fontKerning = "normal";
    g.textBaseline = "alphabetic"; g.lineCap = "round"; g.lineJoin = "round";
    return this;
  }
  with(fn, a = 1, dx = 0, dy = 0) {
    if (a <= .002) return this;
    const g = this.g; g.save(); g.globalAlpha *= clamp(a); g.translate(dx, dy); fn(this); g.restore(); return this;
  }
  clip(x, y, w, h, fn, r = 0) { const g = this.g; g.save(); g.beginPath(); g.roundRect(x, y, w, h, r); g.clip(); fn(this); g.restore(); return this; }
  rect(x, y, w, h, c, r = 0, a = 1) {
    if (w <= 0 || h <= 0) return this;
    const g = this.g; g.fillStyle = css(c, a); g.beginPath(); g.roundRect(x, y, w, h, Math.min(r, w / 2, h / 2)); g.fill(); return this;
  }
  frame(x, y, w, h, c, r = 0, a = 1, lw = 1) {
    const g = this.g; g.strokeStyle = css(c, a); g.lineWidth = lw; g.beginPath(); g.roundRect(x + lw / 2, y + lw / 2, w - lw, h - lw, Math.max(0, r - lw / 2)); g.stroke(); return this;
  }
  hline(x, y, w, c = P.line) { return this.rect(x, y, w, 1, c); }
  dot(x, y, r, c, a = 1) { const g = this.g; g.fillStyle = css(c, a); g.beginPath(); g.arc(x, y, r, 0, 7); g.fill(); return this; }
  font(size, weight = 500, fam = "Inter") { this.g.font = `${weight} ${size}px ${fam}`; return this; }
  wide(s) { return this.g.measureText(s).width; }
  // o: size, weight, color, a, align (l r c), max, fam, track
  text(s, x, y, o = {}) {
    const g = this.g;
    this.font(o.size || 13, o.weight || 500, o.fam || "Inter");
    g.letterSpacing = (o.track || 0) + "px";
    if (o.max && this.wide(s) > o.max) { while (s.length > 1 && this.wide(s + "…") > o.max) s = s.slice(0, -1); s = s.trimEnd() + "…"; }
    g.textAlign = { l: "left", r: "right", c: "center" }[o.align || "l"];
    g.fillStyle = css(o.color || P.text, o.a ?? 1);
    g.fillText(s, x, y);
    const w = this.wide(s);
    g.letterSpacing = "0px";
    return w;
  }
  icon(name, x, y, size, c, a = 1) {
    const g = this.g, k = size / 24;
    const parts = ICONS.get(name); if (!parts) throw new Error("no icon " + name);
    g.save(); g.translate(x, y); g.scale(k, k);
    for (const p of parts) {
      if (p.fill && !p.stroke) { g.fillStyle = css(c, a); g.fill(p.d, p.rule); }
      else { g.strokeStyle = css(c, a); g.lineWidth = p.w; g.stroke(p.d); }
    }
    g.restore(); return this;
  }
  // Digits that roll, one drum for each place. v: the number, dec: places after the point.
  roll(v, x, y, o = {}) {
    const size = o.size || 13, dec = o.dec ?? 0, g = this.g;
    this.font(size, o.weight || 500, o.fam || "Inter");
    g.textAlign = "center";
    const dw = this.wide("0") * 1.02, pt = this.wide(".") * 1.05, scaled = Math.max(0, v) * Math.pow(10, dec);
    const places = Math.max(dec + 1, Math.floor(Math.log10(Math.max(1, scaled) + 1e-6)) + 1);
    let width = places * dw + (dec ? pt : 0), cx = o.align === "r" ? x - width : x;
    const col = c => css(o.color || P.text, (o.a ?? 1) * c);
    for (let i = places - 1; i >= 0; i--) {
      const unit = scaled / Math.pow(10, i), lowFrac = i === 0 ? unit - Math.floor(unit) : Math.max(0, (unit - Math.floor(unit)) * Math.pow(10, i) - (Math.pow(10, i) - 1));
      const d = Math.floor(unit) % 10, k = smooth(seg(lowFrac, .66, 1)), lh = size * 1.05;
      g.save(); g.beginPath(); g.rect(cx - 1, y - size * .98, dw + 2, size * 1.28); g.clip();
      g.fillStyle = col(1 - k * .55); g.fillText(String(d), cx + dw / 2, y - k * lh);
      if (k > .001) { g.fillStyle = col(.45 + k * .55); g.fillText(String((d + 1) % 10), cx + dw / 2, y + (1 - k) * lh); }
      g.restore();
      cx += dw;
      if (dec && i === dec) { g.fillStyle = col(1); g.fillText(".", cx + pt / 2, y); cx += pt; }
    }
    return width;
  }
  // A tick that draws itself. k 0..1
  tick(x, y, size, k, on = P.lime, ink = P.ink) {
    const g = this.g;
    this.frame(x, y, size, size, mix(P.faint, on, k), 4, 1, 1.4);
    if (k > .01) {
      const s = size * (.55 + .45 * k); this.rect(x + (size - s) / 2, y + (size - s) / 2, s, s, on, 4, k);
      g.save(); g.strokeStyle = css(ink); g.lineWidth = 1.7; g.setLineDash([size]); g.lineDashOffset = size * (1 - clamp(k * 1.5 - .5));
      g.beginPath(); g.moveTo(x + size * .25, y + size * .52); g.lineTo(x + size * .43, y + size * .69); g.lineTo(x + size * .76, y + size * .33); g.stroke(); g.restore();
    }
    return this;
  }
  // The bar of a torrent; `live` lights its front edge.
  bar(x, y, w, h, k, c, live = 0, t = 0) {
    const g = this.g;
    this.rect(x, y, w, h, P.miss, h / 2);
    const f = Math.max(k * w, k > 0 ? h : 0);
    if (f <= 0) return this;
    this.rect(x, y, f, h, c, h / 2);
    if (live > .01) this.clip(x, y, f, h, () => {
      const e = x + f, gr = g.createLinearGradient(e - 46, 0, e, 0);
      gr.addColorStop(0, "rgba(255,255,255,0)"); gr.addColorStop(1, css(P.white, live));
      g.fillStyle = gr; g.fillRect(e - 46, y, 46, h);
      const s = x + ((t * .42) % 1.35 - .2) * w, g2 = g.createLinearGradient(s - 34, 0, s + 34, 0);
      g2.addColorStop(0, "rgba(255,255,255,0)"); g2.addColorStop(.5, css(P.white, .55 * live)); g2.addColorStop(1, "rgba(255,255,255,0)");
      g.fillStyle = g2; g.fillRect(s - 34, y, 68, h);
    }, h / 2);
    return this;
  }
}

// Typing: when each key goes down. A hand, not a metronome.
function typing(s, from, pace, seed = 1) {
  const at = []; let t = from;
  for (let i = 0; i < s.length; i++) {
    at.push(t);
    t += pace * (.62 + .85 * hash(seed + i * 3.7)) * (s[i] === " " ? 1.35 : 1) * (i % 5 === 4 ? 1.25 : 1);
  }
  at.end = t;
  return at;
}
// Letters come hot and cool down to the colour of the text. Returns where the caret stands, smoothly.
function typed(sh, s, at, t, x, y, o = {}) {
  sh.font(o.size || 13, o.weight || 500, o.fam || "Inter");
  const xs = [0]; for (let i = 1; i <= s.length; i++) xs.push(sh.wide(s.slice(0, i)));
  let caret = 0;
  for (let i = 0; i < s.length; i++) {
    const age = t - at[i];
    if (age < 0) break;
    const k = out(age / .13), hot = Math.exp(-age / .22);
    caret = lerp(xs[i], xs[i + 1], out(age / .085));
    sh.text(s[i], x + xs[i], y + (1 - k) * 1.6, { ...o, color: mix(o.color || P.text, o.hot || P.lime, hot), a: k });
  }
  return { x: x + caret, w: xs[s.length], last: Math.max(-9, ...at.filter(a => a <= t)) };
}
// A caret that rests lit while the hand works and breathes when it stops.
function caret(sh, x, y, h, t, last, c = P.lime, a = 1) {
  const idle = t - last, b = idle < .45 ? 1 : .5 + .5 * Math.cos((idle - .45) * 2 * Math.PI / 1.06);
  sh.rect(x + .6, y, 1.5, h, c, .75, a * (.08 + .92 * smooth(clamp(b * 1.5 - .25))));
}

// The pointer: the same arrow the first film had, drawn finer.
const ARROW = [[0, 0], [0, 16.2], [3.7, 12.7], [6.4, 18.9], [8.9, 17.8], [6.3, 11.8], [11.4, 11.4]];
function drawPointer(sh) {
  const g = sh.begin(null).g;
  g.translate(2, 2);
  g.beginPath(); ARROW.forEach(([x, y], i) => i ? g.lineTo(x, y) : g.moveTo(x, y)); g.closePath();
  g.lineWidth = 2.2; g.strokeStyle = "#000"; g.stroke(); g.fillStyle = "#f4f4f6"; g.fill();
}

// ---- parts of the window ----------------------------------------------------------------------
function button(sh, x, y, w, h, label, o = {}) {
  const k = o.press || 0;
  sh.rect(x + k, y + k * .6, w - 2 * k, h - 1.2 * k, mix(o.bg || P.card2, P.white, (o.hover || 0) * .10 - 0), o.r ?? 8);
  if (o.border) sh.frame(x, y, w, h, o.border, o.r ?? 8);
  let tx = x + w / 2;
  if (o.icon) { sh.font(o.size || 13, 600); const tw = sh.wide(label), all = 16 + 7 + tw, sx = x + (w - all) / 2; sh.icon(o.icon, sx, y + h / 2 - 8, 16, o.color || P.text); sh.text(label, sx + 23, y + h / 2 + 4.6, { weight: 600, size: o.size || 13, color: o.color || P.text }); }
  else sh.text(label, tx, y + h / 2 + 4.6, { weight: 600, size: o.size || 13, align: "c", color: o.color || P.text });
}
// A row of the list as Tablo draws it, closer: a sign, the name over one grey line, the bar, a speed or a place.
// r: {icon, sign, name, line, k, bar, right, rightColor}; o: {w, h, x, sel, bar: [x, width], bare, size}
const ROW = 58;
function row(sh, r, y, o = {}) {
  const w = o.w || 460, h = o.h || ROW, m = y + h / 2, x = o.x || 0, B = o.bar || [w - 218, 92], z = o.size || 17.5, tx = x + (r.icon ? 50 : 18);
  if (o.sel) sh.rect(x, y, w, h, o.selColor || P.white, 0, .055 * o.sel);
  if (r.icon) sh.icon(r.icon, x + 16, m - 11, 22, r.sign || P.text);
  sh.text(r.name, tx, r.line ? m - 3 : m + z * .35, { size: z, weight: 600, color: r.color || P.text, track: -.15, max: r.max });
  if (r.line) sh.text(r.line, tx, m + 17, { size: z * .78, color: r.lineColor || P.text2 });
  if (r.k !== undefined) sh.bar(x + B[0], m - 3.5, B[1], 7, r.k, r.bar || P.text, r.live || 0, o.t || 0);
  if (r.right) sh.text(r.right, x + w - 18, m + 5.4, { size: z * .86, weight: 600, align: "r", color: r.rightColor || P.text });
  if (!o.bare) sh.hline(x, y + h - 1, w, P.line);
}
// Where the pointer is: keys of [t, x, y]; a hand moves in a shallow arc. And how far a button is pressed by a click at a moment.
function hand(keys, t) {
  if (t <= keys[0][0]) return keys[0].slice(1);
  for (let i = 1; i < keys.length; i++) {
    const [a, ax, ay] = keys[i - 1], [b, bx, by] = keys[i];
    if (t < b) { const k = inout(t, a, b), bow = Math.sin(Math.PI * k) * .055; return [ax + (bx - ax) * k + (by - ay) * bow, ay + (by - ay) * k - (bx - ax) * bow]; }
  }
  return keys[keys.length - 1].slice(1);
}
const click = (t, at) => smooth(seg(t, at - .07, at)) * (1 - smooth(seg(t, at + .05, at + .22)));
