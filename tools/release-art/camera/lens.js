// A camera in front of sheets of light. Every pixel is the mean of many rays through a real aperture while the shutter is
// open, so blur, bokeh and motion come from the optics and not from a filter.
//
// The aperture is cut in the shape of BoltTorrent's bolt, as photographers cut a card and put it over the lens: a small light
// out of focus is a small bolt. Lights themselves are drawn as such (`lights`), a ray would hit them too rarely.
//
// A layer is a drawing on a plane anywhere in space; `thick` gives it a body behind its face (letters, keys, slabs). The one
// marked `floor` is glass: it mirrors what stands on it (`mirror`) and takes its light (`spill`).
"use strict";

const MAXL = 12, IRIS = 2048;

const VS = `#version 300 es
void main(){ vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2. - 1., 0., 1.); }`;

const each = f => Array.from({ length: MAXL }, (_, i) => f(i)).join("\n");
const LENS = `#version 300 es
precision highp float; precision highp int; precision highp sampler2D;
#define ML ${MAXL}
out vec4 o;
${each(i => `uniform sampler2D uT${i};`)}
uniform sampler2D uIris;
uniform int uNL, uN, uSeed;
uniform vec3 uO0[ML], uO1[ML], uU[ML], uV[ML];
uniform vec4 uS[ML];                // width, height, corner radius, opacity
uniform vec4 uK[ML];                // glow of the bright parts, light on the edge, shadow, dimmed to
uniform vec4 uM[ML];                // thickness, seen in the glass, light it throws, is glass
uniform vec3 uSide[ML];             // the colour of a body's sides
uniform float uDens[ML];
uniform vec2 uRes, uField;
uniform vec3 uC0, uC1; uniform mat3 uR0, uR1;
uniform vec3 uQ0, uQ1, uPlane0, uPlane1;
uniform float uAp, uGlass, uFog, uRound;
uniform vec3 uSky;

uint h(uint x){ x ^= x >> 16; x *= 0x7feb352du; x ^= x >> 15; x *= 0x846ca68bu; x ^= x >> 16; return x; }
float r(uint x){ return float(h(x)) / 4294967296.; }

vec4 tex(int i, vec2 uv, float lod){
${each(i => `  if (i == ${i}) return textureLod(uT${i}, uv, lod);`)}
  return vec4(0.);
}
float box(vec2 p, vec2 b, float rad){ vec2 q = abs(p) - b + rad; return min(max(q.x, q.y), 0.) + length(max(q, 0.)) - rad; }

// Whites and the lemon burn; a red or a grey thing keeps its colour.
vec3 bright(vec3 c, float g){ return c * (1. + g * smoothstep(.28, .92, dot(c, vec3(.2126, .7152, .0722)))); }

// The room as glass sees it: a tall window far to the left, a lamp, nothing else.
vec3 envir(vec3 p, vec3 d){
  if (d.z <= .02) return vec3(0.);
  vec2 q = p.xy + d.xy * ((1500. - p.z) / d.z);
  float w = smoothstep(420., -420., box(q - vec2(-900., -700.), vec2(420., 760.), 60.));
  float l = exp(-dot(q - vec2(1900., -300.), q - vec2(1900., -300.)) / 260000.);
  return vec3(.50, .62, .80) * w * .5 + vec3(1., .72, .42) * l * .42 + vec3(.012, .013, .016);
}

float shade(vec3 P, vec3 n0, int from, float tau){
  float s = 1.;
  for (int j = from + 1; j < uNL; j++) {
    if (uK[j].z <= 0. || uS[j].w <= .001) continue;
    vec3 O = mix(uO0[j], uO1[j], tau);
    vec3 n = cross(uU[j], uV[j]);
    if (dot(n, n0) < .35) continue;
    float dz = dot(O - P, n);
    if (dz <= .05) continue;
    vec3 L = P + (n + vec3(-.10, -.42, 0.)) * dz - O;
    float d = box(vec2(dot(L, uU[j]), dot(L, uV[j])) - uS[j].xy * .5, uS[j].xy * .5, uS[j].z + dz * .4);
    float b = dz * .95 + .6;
    s *= 1. - uK[j].z * uS[j].w * smoothstep(b, -b, d);
  }
  return s;
}

// Light that bright letters throw on the glass before and behind them.
vec3 spill(vec3 P, int me, float tau){
  vec3 s = vec3(0.);
  for (int j = 0; j < uNL; j++) {
    if (j == me || uM[j].z <= 0. || uS[j].w <= .001) continue;
    vec3 O = mix(uO0[j], uO1[j], tau), loc = P - O;
    vec2 q = vec2(dot(loc, uU[j]), dot(loc, uV[j])), c = clamp(q, uS[j].xy * .08, uS[j].xy * .92);
    float f = dot(loc, cross(uU[j], uV[j]));
    float d2 = f * f + dot(q - c, q - c), hh = uS[j].y * .55;
    vec4 t = tex(j, c / uS[j].xy, 5.5);
    s += t.rgb * t.a * uM[j].z * uS[j].w * (f > 0. ? 1. : .55) * hh * hh / (hh * hh + d2 * 2.2);
  }
  return s;
}
// What stands on the glass, seen in it.
vec3 mirror(vec3 P, vec3 R, int me, float tau){
  for (int j = uNL - 1; j >= 0; j--) {
    if (j == me || uM[j].y <= 0. || uS[j].w <= .001) continue;
    vec3 nn = cross(uU[j], uV[j]); float dn = dot(R, nn);
    if (abs(dn) < .001) continue;
    float t = dot(mix(uO0[j], uO1[j], tau) - P, nn) / dn;
    if (t <= .01) continue;
    vec3 loc = P + R * t - mix(uO0[j], uO1[j], tau);
    vec2 q = vec2(dot(loc, uU[j]), dot(loc, uV[j]));
    if (box(q - uS[j].xy * .5, uS[j].xy * .5, uS[j].z) > 0.) continue;
    vec4 c = tex(j, q / uS[j].xy, 2.5);
    if (c.a > .02) return bright(c.rgb, uK[j].x) * uK[j].w * c.a * uS[j].w * uM[j].y;
  }
  return vec3(0.);
}

void main(){
  vec2 px = vec2(gl_FragCoord.x, uRes.y - gl_FragCoord.y);
  uint k0 = uint(gl_FragCoord.x) + 4099u * uint(gl_FragCoord.y);
  uint k = k0 + 7919u * uint(uSeed);
  vec2 off = vec2(r(k), r(k + 77777u));
  float ot = r(k + 31337u);
  int start = int(h(k + 555555u) % ${IRIS}u);
  float toPix = 2. * uField.x / uRes.x, turn = 6.2831853 * r(k + 424243u); vec2 spin = vec2(cos(turn), sin(turn));
  vec3 sum = vec3(0.); float ws = 0.;
  for (int i = 0; i < uN; i++) {
    float n = float(i);
    vec2 u = fract(off + n * vec2(.7548776662466927, .5698402909980532));
    float tau = fract(ot + (n + .5) / float(uN));
    vec3 C = mix(uC0, uC1, tau);
    mat3 R = mat3(mix(uR0[0], uR1[0], tau), mix(uR0[1], uR1[1], tau), mix(uR0[2], uR1[2], tau));
    // a pixel sees a little more than its own square: no steps on slanted lines
    vec2 jit = vec2(u.x + r(k + uint(i) * 13u) - 1., u.y + r(k + uint(i) * 29u + 5u) - 1.) * .78;
    vec2 s = ((px + jit) / uRes * 2. - 1.) * uField;
    vec3 way = R[2] + s.x * R[0] + s.y * R[1];
    vec3 pl = normalize(mix(uPlane0, uPlane1, tau));
    vec3 P = C + way * clamp(dot(mix(uQ0, uQ1, tau) - C, pl) / min(dot(way, pl), -.04), 1., 9000.);
    vec4 ir = texelFetch(uIris, ivec2((start + i) % ${IRIS}, 0), 0);
    vec2 lens = mix(ir.xy, mat2(spin.x, spin.y, -spin.y, spin.x) * ir.zw, uRound);
    float w = 1.;
    vec3 L = C + uAp * (lens.x * R[0] + lens.y * R[1]);
    vec3 d = normalize(P - L);
    float focus = length(P - L);
    vec3 col = vec3(0.); float T = 1.;
    for (int j = uNL - 1; j >= 0; j--) {
      if (uS[j].w <= .001) continue;
      vec3 O = mix(uO0[j], uO1[j], tau);
      vec3 nn = cross(uU[j], uV[j]);
      float dn = dot(d, nn);
      if (dn >= -.001) continue;
      float t = dot(O - L, nn) / dn;
      if (t <= 0.) continue;
      vec3 H = L + d * t, loc = H - O;
      vec2 q2 = vec2(dot(loc, uU[j]), dot(loc, uV[j]));
      float sd = box(q2 - uS[j].xy * .5, uS[j].xy * .5, uS[j].z);
      float pix = t * toPix, coc = uAp * abs(t - focus) / focus;
      float lod = log2(max(uDens[j] * max(pix * .55, coc * .16), 1.));
      vec4 c = sd > 0. ? vec4(0.) : tex(j, q2 / uS[j].xy, lod);
      float fogged = uFog > 0. ? exp(-max(t - focus, 0.) / uFog) : 1.;
      if (uM[j].x > 0. && c.a < .5) {             // past the face: does the ray meet the body behind it?
        vec2 dq = vec2(dot(d, uU[j]), dot(d, uV[j])) / -dn * uM[j].x;
        float hit = -1.; float st = r(k + uint(i) * 71u + 3u);
        for (int m = 0; m < 9; m++) {
          vec2 q = q2 + dq * (float(m) + st) / 9.;
          if (box(q - uS[j].xy * .5, uS[j].xy * .5, uS[j].z) > 0.) continue;
          if (tex(j, q / uS[j].xy, max(lod - 1., 0.)).a > .5) { hit = (float(m) + st) / 9.; q2 = q; break; }
        }
        if (hit >= 0.) {
          vec2 e = vec2(1.6 / uDens[j] * exp2(max(lod, 1.)), 0.), uv = 1. / uS[j].xy;
          vec2 g = vec2(tex(j, (q2 - e.xy) * uv, lod).a - tex(j, (q2 + e.xy) * uv, lod).a, tex(j, (q2 - e.yx) * uv, lod).a - tex(j, (q2 + e.yx) * uv, lod).a);
          if (box(q2 - uS[j].xy * .5, uS[j].xy * .5, uS[j].z) > -1.) g = normalize(q2 - uS[j].xy * .5 + 1e-4) * vec2(.4, 1.);
          vec3 sn = normalize(uU[j] * g.x + uV[j] * g.y + nn * .02 + 1e-5);
          float up = .16 + .62 * max(dot(sn, vec3(-.30, -.62, .72)), 0.) + .22 * max(dot(sn, vec3(.9, .1, .3)), 0.);
          vec3 e2 = uSide[j] * up * (1. - .55 * hit) * uK[j].w * fogged;
          float al = uS[j].w * (1. - c.a);
          col += T * al * e2; T *= 1. - al;
          if (T < .004) break;
          if (sd > 0.) continue;
        }
      }
      if (sd > 0.) continue;
      float ca = -dn, al = c.a * uS[j].w;
      vec3 e = bright(c.rgb, uK[j].x) * uK[j].w * (uM[j].w > .5 ? mix(.55, 1., ca) : 1.) * fogged;
      if (uM[j].w > .5) e += (c.rgb * 1.2 + .02) * spill(H, j, tau) * fogged;
      e *= shade(H, nn, j, tau);
      if (uK[j].y > 0.) {                       // light caught by the edge of a panel
        float up = clamp(.62 - (q2.y / uS[j].y - .5) * 1.1, .12, 1.);
        e += uK[j].y * vec3(.86, .92, 1.) * up * smoothstep(-1.5, -.1, sd) * fogged;
      }
      if (uM[j].w > .5) {                       // glass
        float a = 6.2832 * r(k + uint(i) * 97u + 9u), q = sqrt(-2. * log(max(r(k + uint(i) * 101u + 2u), 1e-5))) * .012;
        vec3 rn = normalize(nn + (cos(a) * uU[j] + sin(a) * uV[j] * 1.8) * q), rr = reflect(d, rn);
        float F = .04 + .96 * pow(1. - ca, 5.);
        e += (envir(H, rr) * .8 + mirror(H, rr, j, tau) * 1.6) * F * uGlass * fogged;
      }
      col += T * al * e;
      T *= 1. - al;
      if (T < .004) break;
    }
    col += T * uSky;
    sum += min(col, vec3(24.)) * w; ws += w;
  }
  o = vec4(sum / max(ws, 1e-3), 1.);
}`;

// A small light, as the lens sees it: the shape of the aperture, larger the further it is from the focus.
const SPARK_V = `#version 300 es
precision highp float;
layout(location = 0) in vec4 aAt;     // centre in clip space, half size in clip space
layout(location = 1) in vec4 aCol;    // light, turn
out vec2 vUv; out vec3 vCol;
void main(){
  vec2 q = vec2((gl_VertexID & 1) * 2 - 1, (gl_VertexID >> 1) * 2 - 1);
  float c = cos(aCol.a), s = sin(aCol.a);
  vUv = q * .5 + .5; vCol = aCol.rgb;
  gl_Position = vec4(aAt.xy + vec2(q.x * c - q.y * s, q.x * s + q.y * c) * aAt.zw, 0., 1.);
}`;
const SPARK_F = `#version 300 es
precision highp float; in vec2 vUv; in vec3 vCol; out vec4 o; uniform sampler2D uT;
void main(){ vec2 t = texture(uT, vec2(vUv.x, 1. - vUv.y)).rg; o = vec4(vCol * (t.r * .62 + t.g * .75), 1.); }`;

// Light that spreads in the glass of the lens and in the film: a pyramid of soft copies.
const DOWN = `#version 300 es
precision highp float; out vec4 o; uniform sampler2D uT; uniform vec2 uRes;
void main(){ vec2 uv = gl_FragCoord.xy / uRes, e = .5 / uRes;
  vec3 c = textureLod(uT, uv, 0.).rgb * 4.;
  c += textureLod(uT, uv + vec2(e.x, e.y) * 1.6, 0.).rgb + textureLod(uT, uv + vec2(-e.x, e.y) * 1.6, 0.).rgb
     + textureLod(uT, uv + vec2(e.x, -e.y) * 1.6, 0.).rgb + textureLod(uT, uv - vec2(e.x, e.y) * 1.6, 0.).rgb;
  o = vec4(c / 8., 1.); }`;
const UP = `#version 300 es
precision highp float; out vec4 o; uniform sampler2D uT, uB; uniform vec2 uRes, uSrc; uniform float uK;
void main(){ vec2 uv = gl_FragCoord.xy / uRes, e = 1. / uSrc; vec3 c = vec3(0.);
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++)
    c += textureLod(uT, uv + vec2(x, y) * e, 0.).rgb * float((2 - abs(x)) * (2 - abs(y)));
  o = vec4(mix(textureLod(uB, uv, 0.).rgb, c / 16., uK), 1.); }`;

// A drawing comes to the card as plain bytes (5 ms); straight into an sRGB texture it takes 115.
const COPY = `#version 300 es
precision highp float; out vec4 o; uniform sampler2D uT;
void main(){ vec4 c = texelFetch(uT, ivec2(gl_FragCoord.xy), 0);
  o = vec4(mix(c.rgb / 12.92, pow((c.rgb + .055) / 1.055, vec3(2.4)), step(.04045, c.rgb)), c.a); }`;

const GRADE = `#version 300 es
precision highp float; out vec4 o;
uniform sampler2D uT, uG1, uG2; uniform vec2 uRes;
uniform float uExp, uGlow, uHal, uVig, uFade, uGrain, uTime, uWarm, uWords;
float h(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
vec3 film(vec3 x){          // soft shoulder, deep but open blacks, colour kept in the lights
  const mat3 A = mat3(.842479, .0423282, .0423756, .0784336, .878469, .0784336, .0792237, .0791661, .879142);
  const mat3 B = mat3(1.19688, -.0528968, -.0529716, -.0980209, 1.1519, -.0980434, -.0990297, -.0989612, 1.15107);
  x = A * max(x, 0.);
  x = clamp((log2(max(x, 1e-10)) + 12.47393) / 16.5, 0., 1.);
  vec3 a = x * x, b = a * a;
  x = 15.5 * b * a - 40.14 * b * x + 31.96 * b - 6.868 * a * x + .4298 * a + .1191 * x - .00232;
  x = pow(max(x, 0.), vec3(1.30));                    // contrast
  float l = dot(x, vec3(.2126, .7152, .0722));
  x = max(mix(vec3(l), x, 1.46), 0.);                 // and its colours
  return clamp(B * x, 0., 1.);
}
float noise(vec2 p, float s){ return h(p + s) + h(p * 1.7 + 11.3 + s * 1.3) - 1.; }
void main(){
  vec2 uv = gl_FragCoord.xy / uRes, c0 = uv - .5;
  float rr = dot(c0, c0);
  vec2 sh = c0 * rr * .0036;                          // colours part a little towards the corners
  vec3 c = vec3(texture(uT, uv + sh).r, texture(uT, uv).g, texture(uT, uv - sh).b);
  vec3 g1 = texture(uG1, uv).rgb, g2 = texture(uG2, uv).rgb;
  c = mix(c, g1 * .55 + g2 * .45, uGlow);
  c += max(g1 - .10, 0.) * vec3(1., .30, .10) * uHal; // red light come back from behind the film
  // under the words the picture falls out of focus and dims, so that nothing argues with them
  float band = smoothstep(.40, .13, uv.y);
  c = mix(mix(c, min(c, .22), band * uWords), (g1 * .25 + g2 * .75) * .10, band * uWords * .985);
  vec2 v = c0 * vec2(1.5, 1.) * 1.55;
  c *= mix(1., 1. / pow(1. + dot(v, v) * .34, 2.), uVig);
  c *= uExp * mix(vec3(1.), vec3(1.05, 1., .93), uWarm);
  c = film(c);
  float l = dot(c, vec3(.2126, .7152, .0722));
  c += (1. - smoothstep(0., .30, l)) * vec3(-.0015, .0015, .0060);
  c *= uFade;
  float g = noise(floor(gl_FragCoord.xy / 1.5), uTime * 61.7) * .62 + noise(floor(gl_FragCoord.xy / 3.), uTime * 37.1) * .38;
  c += g * uGrain * (.35 + .65 * smoothstep(0., .25, l)) * (1. - .6 * smoothstep(.5, 1., l)) * uFade;
  o = vec4(c + (h(gl_FragCoord.xy + uTime) - .5) / 255., 1.);
}`;

class Lens {
  constructor(cv) {
    const gl = this.gl = cv.getContext("webgl2", { antialias: false, preserveDrawingBuffer: true, alpha: false, powerPreference: "high-performance" });
    this.cv = cv;
    if (!gl.getExtension("EXT_color_buffer_float")) throw new Error("no float targets");
    gl.getExtension("OES_texture_float_linear");
    this.p = { lens: this.prog(LENS), down: this.prog(DOWN), up: this.prog(UP), grade: this.prog(GRADE), copy: this.prog(COPY), spark: this.prog(SPARK_F, SPARK_V) };
    this.plain = gl.createVertexArray();
    gl.bindVertexArray(this.plain);
    this.tex = new Map();
    this.loc = new Map();
  }
  prog(fs, vs = VS) {
    const gl = this.gl, p = gl.createProgram();
    for (const [t, s] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) {
      const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x);
      if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(x));
      gl.attachShader(p, x);
    }
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
    return p;
  }
  u(p, n) {
    const k = p + n;
    if (!this.loc.has(k)) this.loc.set(k, this.gl.getUniformLocation(this.p[p], n));
    return this.loc.get(k);
  }
  // The hole in the card. shapes: polygons [[x, y], …], y down. Both apertures let the same light through.
  iris(shapes) {
    const gl = this.gl, inside = (x, y) => shapes.some(s => { let c = false; for (let i = 0, j = s.length - 1; i < s.length; j = i++) if ((s[i][1] > y) !== (s[j][1] > y) && x < (s[j][0] - s[i][0]) * (y - s[i][1]) / (s[j][1] - s[i][1]) + s[i][0]) c = !c; return c; });
    const xs = shapes.flat().map(p => p[0]), ys = shapes.flat().map(p => p[1]), x0 = Math.min(...xs), y0 = Math.min(...ys), w = Math.max(...xs) - x0, h = Math.max(...ys) - y0;
    const pts = []; let n = 0;
    while (pts.length < IRIS) { n++; const x = x0 + w * ((n * .7548776662466927) % 1), y = y0 + h * ((n * .5698402909980532) % 1); if (inside(x, y)) pts.push([x, y]); }
    const cx = x0 + w / 2, cy = y0 + h / 2, k = Math.sqrt(Math.PI / (w * h * pts.length / n));
    const a = new Float32Array(IRIS * 4);
    pts.forEach(([x, y], i) => { const q = Math.sqrt((i * .7548776662466927) % 1), f = 2 * Math.PI * ((i * .5698402909980532) % 1); a.set([(x - cx) * k, (y - cy) * k, q * Math.cos(f), q * Math.sin(f)], i * 4); });
    this.irisT = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, this.irisT);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, IRIS, 1, 0, gl.RGBA, gl.FLOAT, a);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    // the same shape as a picture for the lights: red the disc, green its bright rim
    const S = 256, half = Math.max(w, h) / 2 * 1.12, cv = document.createElement("canvas"); cv.width = cv.height = S;
    const g = cv.getContext("2d"), path = new Path2D(); shapes.forEach(s => { s.forEach(([x, y], i) => path[i ? "lineTo" : "moveTo"](S / 2 + (x - cx) / half * S / 2, S / 2 + (y - cy) / half * S / 2)); path.closePath(); });
    g.fillStyle = "#000"; g.fillRect(0, 0, S, S); g.fillStyle = "#f00"; g.fill(path); g.save(); g.clip(path); g.globalCompositeOperation = "lighter"; g.strokeStyle = "#0f0"; g.lineWidth = 15; g.lineJoin = "round"; g.filter = "blur(3px)"; g.stroke(path); g.restore();
    this.boltT = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, this.boltT); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, cv); gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    this.boltHalf = half * k;                 // half the picture's side for an aperture of 1
    this.sparkV = gl.createVertexArray(); gl.bindVertexArray(this.sparkV); this.sparkB = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, this.sparkB);
    for (const i of [0, 1]) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 4, gl.FLOAT, false, 32, i * 16); gl.vertexAttribDivisor(i, 1); }
    gl.bindVertexArray(this.plain);
  }
  target(w, h, f) {
    const gl = this.gl, t = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texStorage2D(gl.TEXTURE_2D, 1, f || gl.RGBA16F, w, h);
    for (const [k, v] of [["MIN_FILTER", "LINEAR"], ["MAG_FILTER", "LINEAR"], ["WRAP_S", "CLAMP_TO_EDGE"], ["WRAP_T", "CLAMP_TO_EDGE"]])
      gl.texParameteri(gl.TEXTURE_2D, gl["TEXTURE_" + k], gl[v]);
    const fb = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
    return { t, fb, w, h };
  }
  size(w, h) {
    if (this.w === w && this.h === h) return;
    const gl = this.gl;
    this.w = this.cv.width = w; this.h = this.cv.height = h;
    this.sum = this.target(w, h, gl.RGBA32F);
    this.near = null; this.dn = []; this.upT = [];
    for (let i = 1; i <= 8; i++) {
      const a = Math.max(2, w >> i), b = Math.max(2, h >> i);
      this.dn.push(this.target(a, b)); this.upT.push(this.target(a, b));
    }
  }
  picture(name, canvas) {
    const gl = this.gl;
    let t = this.tex.get(name);
    if (!t || t.w !== canvas.width || t.h !== canvas.height) {
      if (t) { for (const x of [t.t, t.raw]) gl.deleteTexture(x); gl.deleteFramebuffer(t.fb); }
      t = { t: gl.createTexture(), raw: gl.createTexture(), fb: gl.createFramebuffer(), w: canvas.width, h: canvas.height };
      gl.bindTexture(gl.TEXTURE_2D, t.t);
      gl.texStorage2D(gl.TEXTURE_2D, Math.floor(Math.log2(Math.max(t.w, t.h))) + 1, gl.SRGB8_ALPHA8, t.w, t.h);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.bindTexture(gl.TEXTURE_2D, t.raw); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, t.w, t.h);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      gl.bindFramebuffer(gl.FRAMEBUFFER, t.fb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t.t, 0);
      this.tex.set(name, t);
    }
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, t.raw);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, canvas);
    gl.disable(gl.BLEND); gl.disable(gl.SCISSOR_TEST); gl.useProgram(this.p.copy); gl.uniform1i(this.u("copy", "uT"), 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, t.fb); gl.viewport(0, 0, t.w, t.h); gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.bindTexture(gl.TEXTURE_2D, t.t);
    gl.generateMipmap(gl.TEXTURE_2D);
  }
  begin() {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.sum.fb);
    gl.viewport(0, 0, this.w, this.h);
    gl.clearColor(0, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT);
  }
  // One slice of the open shutter. s: cam0, cam1 {c, r[9], q, n}, field, ap, layers [{name, o0, o1, u, v, s, k, m, side, dens}], lights
  expose(s, rays, share, seed) {
    const gl = this.gl, p = "lens";
    if (s.layers.length > MAXL) throw new Error(`${s.layers.length} layers, the lens takes ${MAXL}`);
    gl.useProgram(this.p.lens);
    s.layers.forEach((l, i) => {
      gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, this.tex.get(l.name).t);
      gl.uniform3fv(this.u(p, `uO0[${i}]`), l.o0); gl.uniform3fv(this.u(p, `uO1[${i}]`), l.o1);
      gl.uniform3fv(this.u(p, `uU[${i}]`), l.u); gl.uniform3fv(this.u(p, `uV[${i}]`), l.v);
      gl.uniform4fv(this.u(p, `uS[${i}]`), l.s); gl.uniform4fv(this.u(p, `uK[${i}]`), l.k);
      gl.uniform4fv(this.u(p, `uM[${i}]`), l.m); gl.uniform3fv(this.u(p, `uSide[${i}]`), l.side);
      gl.uniform1f(this.u(p, `uDens[${i}]`), l.dens);
    });
    for (let i = 0; i < MAXL; i++) gl.uniform1i(this.u(p, "uT" + i), i);
    for (let i = s.layers.length; i < MAXL; i++) { gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, this.tex.get(s.layers[0].name).t); }
    gl.activeTexture(gl.TEXTURE0 + MAXL); gl.bindTexture(gl.TEXTURE_2D, this.irisT); gl.uniform1i(this.u(p, "uIris"), MAXL);
    gl.uniform1i(this.u(p, "uNL"), s.layers.length);
    gl.uniform2f(this.u(p, "uRes"), this.w, this.h); gl.uniform2fv(this.u(p, "uField"), s.field);
    for (const i of [0, 1]) {
      const c = i ? s.cam1 : s.cam0;
      gl.uniform3fv(this.u(p, "uC" + i), c.c); gl.uniformMatrix3fv(this.u(p, "uR" + i), false, c.r);
      gl.uniform3fv(this.u(p, "uQ" + i), c.q); gl.uniform3fv(this.u(p, "uPlane" + i), c.n);
    }
    for (const [n, v] of Object.entries({ uAp: s.ap, uGlass: s.glass ?? 1, uFog: s.fog ?? 0, uRound: s.round ?? 0 })) gl.uniform1f(this.u(p, n), v);
    gl.uniform3fv(this.u(p, "uSky"), s.sky || [.0016, .0017, .0022]);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.sum.fb);
    gl.viewport(0, 0, this.w, this.h);
    gl.enable(gl.BLEND); gl.blendColor(0, 0, 0, share); gl.blendFunc(gl.CONSTANT_ALPHA, gl.ONE);
    gl.enable(gl.SCISSOR_TEST);
    // in strips: the computer stays free for its owner between them
    const strips = Math.max(1, Math.round(this.w * this.h * rays / 3e7)), sh = Math.ceil(this.h / strips);
    gl.uniform1i(this.u(p, "uN"), rays); gl.uniform1i(this.u(p, "uSeed"), seed + 1);
    for (let i = 0; i < strips; i++) { gl.scissor(0, i * sh, this.w, sh); gl.drawArrays(gl.TRIANGLES, 0, 3); gl.flush(); }
    gl.disable(gl.SCISSOR_TEST);
    if (s.lights && s.lights.length) this.sparks(s, share);
    gl.disable(gl.BLEND);
  }
  sparks(s, share) {
    const gl = this.gl, { c, r, q, n } = s.cam1, dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], out = [];
    const [R, D, F] = [r.slice(0, 3), r.slice(3, 6), r.slice(6, 9)];
    for (const l of s.lights) {
      const v = l.p.map((x, i) => x - c[i]), z = dot(v, F);
      if (z < 2 || !(l.i > 0)) continue;
      const sx = dot(v, R) / z, sy = dot(v, D) / z, way = F.map((f, i) => f + sx * R[i] + sy * D[i]);
      const zf = Math.min(9000, Math.max(1, dot(q.map((x, i) => x - c[i]), n) / Math.min(dot(way, n), -.04)));      // where this pixel is sharp
      const coc = s.ap * Math.abs(z - zf) / (z * zf), own = (l.r || 1) / z, half = Math.hypot(coc, own * .6);        // in units of the picture at distance 1
      // light seen through a panel that stands before it does not count
      let open = 1;
      for (const y of s.layers) {
        if (l.of === y.name || y.s[3] <= .001 || y.lets) continue;
        const nn = [y.u[1] * y.v[2] - y.u[2] * y.v[1], y.u[2] * y.v[0] - y.u[0] * y.v[2], y.u[0] * y.v[1] - y.u[1] * y.v[0]], dn = dot(v, nn);
        if (Math.abs(dn) < 1e-6) continue;
        const t = dot(y.o1.map((x, i) => x - c[i]), nn) / dn; if (t <= 0 || t >= .995) continue;
        const loc = v.map((x, i) => c[i] + x * t - y.o1[i]), a = dot(loc, y.u), b = dot(loc, y.v);
        if (a > 0 && b > 0 && a < y.s[0] && b < y.s[1]) open *= 1 - y.s[3];
      }
      if (open < .01) continue;
      const blur = smooth(seg(coc / own, .7, 2.6)); if (blur < .01) continue;
      const area = Math.max(half * half, 1e-9), e = l.i * blur * open * Math.min(own * own / area * (l.keep ?? 1) + (l.floor ?? 0), 1.2);
      const k = half * this.boltHalf;
      out.push(sx / s.field[0], -sy / s.field[1], k / s.field[0], k / s.field[1], ...l.c.map(x => x * e * share), 0);
    }
    if (!out.length) return;
    gl.useProgram(this.p.spark); gl.bindVertexArray(this.sparkV); gl.bindBuffer(gl.ARRAY_BUFFER, this.sparkB);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(out), gl.STREAM_DRAW);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, this.boltT); gl.uniform1i(this.u("spark", "uT"), 0);
    gl.blendFunc(gl.ONE, gl.ONE); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, out.length / 8);
    gl.bindVertexArray(this.plain);
  }
  blit(prog, dst, set) {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, dst ? dst.fb : null);
    gl.viewport(0, 0, dst ? dst.w : this.w, dst ? dst.h : this.h);
    gl.useProgram(this.p[prog]);
    gl.uniform2f(this.u(prog, "uRes"), dst ? dst.w : this.w, dst ? dst.h : this.h);
    let i = 0;
    for (const [n, v] of Object.entries(set)) {
      if (v && v.t) { gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, v.t); gl.uniform1i(this.u(prog, n), i++); }
      else if (Array.isArray(v)) gl.uniform2fv(this.u(prog, n), v);
      else gl.uniform1f(this.u(prog, n), v);
    }
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  develop(g) {
    let src = this.sum;
    for (const d of this.dn) { this.blit("down", d, { uT: src }); src = d; }
    const n = this.dn.length;
    const climb = (from, k) => {
      let c = this.dn[from];
      for (let i = from - 1; i >= 0; i--) { this.blit("up", this.upT[i], { uT: c, uB: this.dn[i], uSrc: [c.w, c.h], uK: k }); c = this.upT[i]; }
      return c;
    };
    // near glow and far glow: copy the first out before the second climbs over it
    if (!this.near) this.near = this.target(this.dn[0].w, this.dn[0].h);
    const a = climb(4, .62);
    this.blit("up", this.near, { uT: a, uB: a, uSrc: [a.w, a.h], uK: 0 });
    const b = climb(n - 1, .80);
    this.blit("grade", null, {
      uT: this.sum, uG1: this.near, uG2: b,
      uExp: g.exposure ?? 3, uGlow: g.glow ?? .13, uHal: g.halation ?? .08, uVig: g.vignette ?? .7, uFade: g.fade ?? 1,
      uGrain: g.grain ?? 0, uTime: g.time || 0, uWarm: g.warm ?? .3, uWords: g.words ?? 0,
    });
    const e = this.gl.getError(); if (e) throw new Error("gl " + e);
  }
}
