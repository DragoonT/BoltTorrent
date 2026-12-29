// What every part of BoltTorrent's page is made of: its words, elements, icons, numbers, colours and the way to the
// server. No libraries, no inline code (the page is served with a strict Content-Security-Policy), and every value from
// the server goes into the page as text, never as HTML.

// The page's words are in words.json, English and Russian side by side; http.rs puts them in front of this
// file as WORDS. Every other language comes from its file of languages/ (`speak`). app_test.js tells what
// the page says without asking these tables.
const NB = "\u00a0";
const T = {}, STATES = {}, WAITS = {}, STOPS = {}, LIMITS = {}, STARTUP = {}, COUNTS = {};
const TABLES = { T, STATES, WAITS, STOPS, LIMITS, STARTUP, COUNTS };
// Which plural form a number takes, by language.
const FORMS = {};

// Gives the page a language: `word(table, name)` is a text of it, `form(n)` the plural form of a number.
function learn(code, locale, word, form) {
  for (const [name, table] of Object.entries(TABLES)) {
    table[code] = Object.fromEntries(Object.keys(WORDS[name]).map((k) => [k, word(name, k)]));
  }
  T[code].locale = locale;
  FORMS[code] = form;
}

learn("en", "en-US", (table, k) => WORDS[table][k][0], (n) => (n === 1 ? 0 : 1));
learn("ru", "ru-RU", (table, k) => WORDS[table][k][1], (n) => {
  const d = n % 10; const h = n % 100;
  if (d === 1 && h !== 11) return 0;
  return d >= 2 && d <= 4 && (h < 12 || h > 14) ? 1 : 2;
});

// The page's language for "ru-RU" or "ru", if it has one already.
const known = (locale) => Object.keys(T).find((l) => (locale || "").toLowerCase().startsWith(l.toLowerCase()));
let lang = known(navigator.language) || "en";

// "{n} of {all}" with its values.
const fill = (text, values) => text.replace(/\{(\w+)\}/g, (all, k) => (k in values ? values[k] : all));
const t = (k, values) => {
  const text = (T[lang] && T[lang][k]) || T.en[k] || k;
  return values ? fill(text, values) : text;
};
// "3 torrents", in the form the number takes.
function count(k, n) {
  return `${n}${NB}${form(k, n)}`;
}
function form(k, n) {
  const forms = COUNTS[lang][k];
  return forms[FORMS[lang](n)] || forms[forms.length - 1];
}

// Speaks the language of `locale` ("hu-HU"): one the page has, else what the server has a translation
// for. Without one it stays as it is.
async function speak(locale) {
  if (known(locale)) {
    lang = known(locale);
  } else if (locale) {
    try {
      const r = await fetch(`words?lang=${encodeURIComponent(locale)}`, { credentials: "same-origin" });
      if (!r.ok) return;
      const own = JSON.parse(await r.text());
      // The forms of 0 to 199: no language looks further than a number's last two digits.
      learn(own.lang, own.lang, (table, k) => own.words[table][k], (n) => Number(own.forms[n < 200 ? n : 100 + (n % 100)]));
      lang = own.lang;
    } catch (e) { return; }
  }
  document.documentElement.lang = lang;
}

// The tables: T is the page itself. STATES are a torrent's states as the WebAPI names them. WAITS is what a
// checkingResumeData one waits for (bolttorrent_waits): to be loaded at a start, or its check; issue #24: in
// Russian «загрузка» is downloading, the app opens its own list. STOPS tell why a stopped one is (stop_reason,
// issue #39) in the words of the app's list, with the whole of it for the hint (`…_hint`); a limit's hint has the
// numbers (limitHint, LIMITS). STARTUP is a long start of the download session (bolt_startup): its steps, and
// where the torrents are. COUNTS are the plurals.

// A torrent's state in words. checkingResumeData is qBittorrent's word for both a torrent not
// loaded yet at a start and one waiting for its check: bolttorrent_waits says which.
function stateLabel(x) {
  // A check paused midway starts over when resumed: what is here is not known till then.
  if (x.bolttorrent_check_paused === true) return t("checkPaused");
  const waits = (WAITS[lang] || WAITS.en)[x.bolttorrent_waits];
  if (x.state === "checkingResumeData" && waits) return waits;
  const stop = isStopped(x) && (STOPS[lang] || STOPS.en)[x.stop_reason];
  if (stop) return stop + restLabel(x);
  return ((STATES[lang] || STATES.en)[x.state] || x.state) + restLabel(x);
}

const isStopped = (x) => x.state === "stoppedDL" || x.state === "stoppedUP";

// The whole reason of a state for the pointer: an error's text, why it is stopped.
function stateHint(x) {
  if (x.error) return x.error;
  if (!isStopped(x)) return "";
  if (x.stop_reason === "limit") return limitHint(x);
  return (STOPS[lang] || STOPS.en)[`${x.stop_reason}_hint`] || "";
}

// Which share limit it reached, with the numbers, and whether it is its category's.
function limitHint(x) {
  const w = LIMITS[lang] || LIMITS.en;
  const cat = S.categories[x.category] || {};
  const facts = [];
  const add = (text, own) => {
    const follows = (v) => v === undefined || v === -2;
    facts.push(follows(x[own]) && !follows(cat[own]) ? `${text} (${fill(w.from, { c: x.category })})` : text);
  };
  if (x.max_ratio >= 0 && x.ratio >= x.max_ratio) add(fill(w.ratio, { a: num(x.ratio, 2), b: num(x.max_ratio, 2) }), "ratio_limit");
  const most = x.max_seeding_time * 60;
  if (most >= 0 && x.seeding_time >= most) add(fill(w.time, { a: span(x.seeding_time), b: span(most) }), "seeding_time_limit");
  // The server does not say how long it has been idle: only that the limit is there.
  if (!facts.length && x.max_inactive_seeding_time >= 0) {
    add(fill(w.idle, { d: span(x.max_inactive_seeding_time * 60) }), "inactive_seeding_time_limit");
  }
  const text = facts.join(", ");
  return text ? text[0].toUpperCase() + text.slice(1) : w.changed;
}

// Issue #32: it downloads what is missing while its files on the disk wait for their check, or
// while they are read: how much of them, or how far the check is.
function restLabel(x) {
  // Issue #176: how much of the room for its files is taken.
  if (x.state === "allocating") return typeof x.bolttorrent_reserved === "number" ? ` ${num(x.bolttorrent_reserved * 100, 0)} %` : "";
  if (!(x.bolttorrent_unchecked > 0)) return "";
  const read = x.bolttorrent_unchecked_progress;
  if (typeof read === "number") {
    const far = `${num(read * 100, 0)} %`;
    return x.state === "checkingDL" ? ` ${far}` : `, ${t("restChecked")} ${far}`;
  }
  const word = x.state === "stoppedDL" || x.state === "queuedDL" ? "restStands" : "restWaits";
  return `, ${size(x.bolttorrent_unchecked)} ${t(word)}`;
}

// The files are checked (`progress` is how far the check read) or wait for a check (nothing is
// known of them yet: no percent, no time left).
const CHECKING = ["checkingUP", "checkingDL", "checkingResumeData"];

// ---- elements -----------------------------------------------------------------------------------

const $ = (s, r = document) => r.querySelector(s);
const phone = matchMedia("(max-width: 720px)");
const touch = matchMedia("(pointer: coarse)");
const dark = matchMedia("(prefers-color-scheme: dark)");
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const MOD = /mac|iphone|ipad/i.test(navigator.userAgent || "") ? "⌘" : "Ctrl+";

// Kept in this browser, for this browser: the look, the theme, the text. Without a place to keep it (a private window) it is only forgotten.
function kept(k, v) {
  try {
    if (v === undefined) return localStorage.getItem(`bt-${k}`);
    localStorage.setItem(`bt-${k}`, v);
  } catch (e) { /* nothing is kept */ }
  return null;
}

const OWN = ["value", "checked", "disabled", "hidden", "inert", "tabIndex"];
function el(tag, attrs, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k === "class") e.className = v;
    else if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (OWN.includes(k)) e[k] = v;
    else e.setAttribute(k, v === true ? "" : v);
  }
  e.append(...kids.flat(9).filter((x) => x !== null && x !== undefined && x !== false));
  return e;
}

// The pictures are the page's own (icons.js), never the server's: the one place where markup is read.
function svg(view, body, attrs) {
  const s = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  s.setAttribute("viewBox", view);
  for (const [k, v] of Object.entries(attrs)) s.setAttribute(k, v);
  s.innerHTML = body;
  return s;
}
const icon = (name, px = 18) => svg(name === "bolt" ? "0 0 100 100" : "0 0 24 24", ICONS[name], { width: px, height: px, "aria-hidden": "true", ...(name === "bolt" ? { fill: "currentColor" } : {}) });
const logo = () => svg(LOGO.view, LOGO.body, { class: "logo", role: "img", "aria-label": "BoltTorrent" });

// A tooltip says the name and the key; the name alone is what a screen reader gets.
const ico = (name, label, onclick, cls = "", px = 18, key) => el("button", { class: `ico press ${cls}`, type: "button", "aria-label": label, "data-tip": label, "data-key": key, onclick }, icon(name, px));
const btn = (label, name, onclick, cls = "") => el("button", { class: `btn press ${cls}`, type: "button", onclick }, name && icon(name, 17), el("span", {}, label));
const submit = (label, name, cls = "main") => { const b = btn(label, name, null, cls); b.setAttribute("type", "submit"); return b; };
const share = (v) => `--v:${Math.max(0, Math.min(100, v * 100)).toFixed(1)}`;
const line = (v, cls = "") => el("div", { class: `line ${cls}`, "aria-hidden": "true" }, el("i", { style: share(v) }));

// Writes only what changed: the list is looked at again every second and a half, and a hover, a focus and a text being
// selected have to outlive that.
function put(node, text) { if (node.textContent !== String(text)) node.textContent = text; }
function mark(node, cls) { if (node.className !== cls) node.className = cls; }
function set(node, name, value) { if (node.getAttribute(name) !== value) node.setAttribute(name, value); }
function slide(node, v) { set(node.firstChild, "style", share(v)); }

// ---- numbers and dates --------------------------------------------------------------------------

const made = new Map();
// One formatter for each kind of number and date: made anew for every cell they cost more than the rest of a row.
function format(kind, make) {
  const key = `${lang} ${kind}`;
  if (!made.has(key)) made.set(key, make(t("locale")));
  return made.get(key);
}
const num = (n, digits) => format(digits, (l) => new Intl.NumberFormat(l, { maximumFractionDigits: digits, minimumFractionDigits: digits })).format(n);

// [number, unit]: three figures are enough to read a size by.
function split(b) {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  let v = Math.max(0, b || 0);
  while (v >= 1000 && i < units.length - 1) { v /= 1024; i++; }
  return [num(v, i && v < 99.95 ? 1 : 0), t(units[i])];
}
const size = (b) => (b === undefined || b === null || b < 0 ? "" : split(b).join(NB));
const speed = (b) => `${size(b)}/${t("second")}`;
const pct = (v, digits = 0) => { const k = 10 ** digits; return `${num(Math.floor((v || 0) * 100 * k + 1e-6) / k, v >= 1 || !v ? 0 : digits)}${NB}%`; };
const times = (r) => num(r || 0, r >= 10 ? 0 : r >= 0.095 || !r ? 1 : 2) + "×";

const NEVER = 8640000;
function span(s) {
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  if (h >= 24) return t("days", { d: Math.floor(h / 24), h: h % 24 });
  return h > 0 ? t("hours", { h, m }) : t("minutes", { m });
}
const eta = (s) => (!s || s >= NEVER ? "∞" : span(Math.max(60, s)));

// `short`: a day, or the time when it is today.
function date(unix, short) {
  if (!unix || unix < 0) return "";
  const d = new Date(unix * 1000);
  const now = new Date();
  if (!short) return format("full", (l) => new Intl.DateTimeFormat(l, { dateStyle: "medium", timeStyle: "short" })).format(d);
  if (d.toDateString() === now.toDateString()) return format("time", (l) => new Intl.DateTimeFormat(l, { timeStyle: "short" })).format(d);
  const same = d.getFullYear() === now.getFullYear();
  return format(same ? "day" : "year", (l) => new Intl.DateTimeFormat(l, { day: "numeric", month: "short", year: same ? undefined : "2-digit" })).format(d);
}

// ---- the server ---------------------------------------------------------------------------------

async function api(path, params, opts) {
  const o = opts || {};
  let body;
  if (o.form) body = o.form;
  else if (params) body = new URLSearchParams(params);
  const r = await fetch(`api/v2/${path}`, {
    method: o.get ? "GET" : "POST",
    body: o.get ? undefined : body,
    credentials: "same-origin",
  });
  if (r.status === 403 && path !== "auth/login") {
    door();
    throw new Error("signed out");
  }
  // not a sign-in that is missing: the request itself was taken for another site's
  if (r.status === 401) throw new Error(t("refused"));
  const text = await r.text();
  if (!r.ok) throw new Error(text || r.statusText);
  if ((r.headers.get("content-type") || "").includes("json")) return JSON.parse(text);
  return text;
}

const get = (path) => api(path, null, { get: true });

async function act(fn) {
  try { await fn(); } catch (e) { if (e.message !== "signed out") toast(e.message); }
}

// ---- colours: the themes and the accent chosen in the program's window ----------------------------------

const PALETTES = {
  classic: { dark: ["classic-dark", "classic-blue", "fjord", "oled", "classic-contrast"], light: ["classic-light", "classic-blue-light", "frost", "parchment"] },
  tablo: { dark: ["night", "graphite", "midnight", "contrast"], light: ["paper", "sand", "chalk"] },
};
// What was chosen on this page, for this browser: a phone and a computer want different ones. "" is as in BoltTorrent, and for
// `mode` as on the device. `font` is "device" or "name:Verdana".
const mine = Object.fromEntries(["mode", "size", "font", ...Object.entries(PALETTES).flatMap(([look, modes]) => Object.keys(modes).map((m) => `${look}_${m}`))].map((k) => [k, kept(k) || ""]));
function prefer(k, v) { mine[k] = v; kept(k, v); }
// Classic's table and details lie on a darker ground as sheets, and «General» opens on a summary, unless the program's window
// has them as they were before. A phone shows one thing at a time and has no need of either.
const sheets = () => S.look === "classic" && !phone.matches && S.theme.classic_sheets !== false;
const summary = () => S.theme.classic_general !== "figures";
const isNight = () => (["dark", "light"].includes(mine.mode) ? mine.mode === "dark" : dark.matches);
// The theme of the look for dark or light: the one chosen here, else the one of the program's window, else the program's first.
const themeOf = (mode) => { const k = `${S.look}_${mode}`, list = PALETTES[S.look][mode]; return [mine[k], S.theme[k]].find((p) => list.includes(p)) || list[0]; };
const rgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
const hex = (c) => `#${c.map((v) => Math.round(v * 255).toString(16).padStart(2, "0")).join("")}`;
const mix = (a, b, p) => a.map((v, i) => v * p + b[i] * (1 - p));
const light = (c) => { const [r, g, b] = c.map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const contrast = (a, b) => { const [x, y] = [light(a), light(b)].sort((m, n) => n - m); return (x + 0.05) / (y + 0.05); };
// The colour, moved towards black or white only as far as it has to be to be seen on `bg` (theme.rs: `readable`).
function readable(c, bg, least, to) {
  for (let i = 0; i <= 20; i++) { const m = mix(to, c, i / 20); if (contrast(m, bg) >= least) return m; }
  return to;
}
const BLACK = [0, 0, 0], WHITE = [1, 1, 1];
function inkFor(c) {
  const deep = mix(c, BLACK, 0.1), pale = mix(c, WHITE, 0.06), best = contrast(deep, c) >= contrast(pale, c) ? deep : pale;
  if (contrast(best, c) >= 4.5) return best;
  return contrast(BLACK, c) >= contrast(WHITE, c) ? BLACK : WHITE;
}
// An accent and its ink, as the window makes them (theme.rs: `accent_pair`): one too pale for a light ground becomes the
// ink on a dark button.
function accentPair(c, bg, text, isDark, look) {
  if (!isDark && look === "tablo" && contrast(c, bg) < 3) return [text, readable(c, text, 7, WHITE)];
  const k = readable(c, bg, 3, isDark ? WHITE : BLACK);
  return [k, inkFor(k)];
}

// ---- the size of the text and its font ----
const SIZES = [90, 100, 110, 120, 130];
const scale = () => (SIZES.includes(Number(mine.size)) ? Number(mine.size) / 100 : 1);
// How high the rows are: in Classic's table, in the other list, on a phone, and there with an error. Whole pixels, the same for
// the style and for the count of the rows in sight.
const HIGH = { tr: 34, row: 54, prow: 88, perr: 138 };
const high = (k) => Math.round(HIGH[k] * scale());
// A name goes into the style in quotes, and only what a font's name is made of: nothing in it can end them.
const FONT_NAME = /^[\p{L}\p{N}][\p{L}\p{M}\p{N} ._+-]{0,62}$/u;
const DEVICE = 'system-ui, -apple-system, "Segoe UI", Roboto, sans-serif';
const fontName = () => { const n = mine.font.startsWith("name:") ? mine.font.slice(5) : ""; return FONT_NAME.test(n) ? n : ""; };
// Whether this device shows a font of that name: a word is as wide in it as in none of the fonts that would stand in.
function fontHere(name) {
  const pen = document.createElement("canvas").getContext("2d"), wide = (f) => { pen.font = `64px ${f}`; return pen.measureText("Willing Жёлтый 0123").width; };
  return FONT_NAME.test(name) && ["monospace", "serif", "sans-serif"].some((f) => wide(`"${name}", ${f}`) !== wide(f));
}
// How much more room a line takes than in Inter at 100 %: another font can be wider at the same size.
let roomy = 1;
function takes(font) {
  const pen = document.createElement("canvas").getContext("2d"), wide = (f) => { pen.font = `600 64px ${f}`; return pen.measureText("Torrents, раздачи 0123456789 MB/s").width; };
  return font ? Math.min(1.4, Math.max(1, wide(font) / wide('Inter, "Inter Hold", sans-serif'))) : 1;
}
// The widths a window is under, for the text that is in it: at 130 % a window of 1300 has room for as much as one of 1000. The
// steps of LARGE are for large text only.
const LARGE = [880, 700, 328];
function fit() { const w = innerWidth / roomy; document.documentElement.dataset.fit = (phone.matches ? [374, 328] : [1340, 1240, 980, 880, 700]).filter((n) => w <= n && (roomy > 1 || !LARGE.includes(n))).join(" "); }
addEventListener("resize", fit);

// The accent chosen in the window and its ink on the ground of an element's theme; null where the theme keeps its own.
function accentOn(e, night) {
  const own = getComputedStyle(e), of = (k) => rgb(own.getPropertyValue(k).trim()), accent = S.theme[`${S.look}_accent`];
  return /^#[0-9a-f]{6}$/i.test(accent || "") ? accentPair(rgb(accent), of("--bg"), of("--text"), night, S.look).map(hex) : null;
}

function paint() {
  const d = document.documentElement, mode = isNight() ? "dark" : "light";
  // Nothing fades from one theme into the other: a hundred colours would each do it by itself.
  d.dataset.still = "";
  d.dataset.look = S.look;
  d.toggleAttribute("data-sheets", sheets());
  d.dataset.palette = themeOf(mode);
  d.toggleAttribute("data-light", mode === "light");
  for (const k of ["--accent", "--accent-ink"]) d.style.removeProperty(k);
  const pair = accentOn(d, mode === "dark");
  if (pair) { d.style.setProperty("--accent", pair[0]); d.style.setProperty("--accent-ink", pair[1]); }
  const font = mine.font === "device" ? DEVICE : fontName() && `"${fontName()}", ${DEVICE}`;
  for (const k of ["--sans", "--display"]) if (font) d.style.setProperty(k, font); else d.style.removeProperty(k);
  roomy = scale() * takes(font);
  d.style.setProperty("--k", String(scale())); d.style.setProperty("--kw", String(Math.max(1, roomy)));
  for (const k of Object.keys(HIGH)) d.style.setProperty(`--${k}`, `${high(k)}px`);
  fit();
  $('meta[name="theme-color"]')?.setAttribute("content", getComputedStyle(d).getPropertyValue(sheets() ? "--ground" : S.look === "classic" ? "--bg-2" : "--bg").trim());
  requestAnimationFrame(() => requestAnimationFrame(() => { delete d.dataset.still; }));
}
