// What the films of 2.8.1 share: the dark card on the lemon ground, a tick that is drawn, the window's own signs.
const CARD = "#1b1c1f", TILE = "#26272b", EDGE_ = "#3b3c43", TRAY_ = "#0f1012";
// a tick of size s round x, y: k 0 to 1 is how much of it is drawn
const tickMark = (g, x, y, s, k, c, lw = 2) => { if (k <= .01) return; turned(g, x, y, 0, s / 16, s / 16, () => { g.setLineDash([15, 15]); g.lineDashOffset = 15 * (1 - clamp(k)); g.strokeStyle = c; g.lineWidth = lw; g.lineCap = g.lineJoin = "round"; g.beginPath(); g.moveTo(-4.6, .3); g.lineTo(-1.4, 3.6); g.lineTo(4.9, -3.4); g.stroke(); g.setLineDash([]); }); };
const winButtons = (g, x, y, c = C.t2) => { icon(g, "minus", x - 116, y, 30, c, { lw: 1.9 }); icon(g, "square", x - 58, y, 25, c, { lw: 1.9 }); icon(g, "close", x, y, 31, c, { lw: 1.9 }); };
// a button of the program, x, y is its middle; p: how far it is pressed
const pill = (g, x, y, w, h, s, o = {}) => turned(g, x, y, 0, 1 - .05 * (o.p || 0), 1 - .05 * (o.p || 0), () => { rr(g, -w / 2, -h / 2, w, h, o.r ?? 18, o.c || "#3a3b42"); say(g, s, 0, (o.size || 32) * .35, o.size || 32, o.ink || C.text, { w: 600, al: "center" }); });
