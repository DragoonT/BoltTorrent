// Drives the running BoltTorrent 2 window through the WebView2 debugging port: runs a script of
// steps inside the page (it can call the app's commands) and takes screenshots. Nothing is
// shown on screen. Started by tools/app-check.ps1.
//
//   node tools/app-check.mjs <port> <steps.json> <outdir>
//
// steps.json: [{ "js": "await ...; return x" } | { "wait": 3 } | { "shot": "name" } | { "hash": "#..." }]

import { writeFileSync, readFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";

const [port, stepsFile, outDir] = process.argv.slice(2);
mkdirSync(outDir, { recursive: true });
const steps = JSON.parse(readFileSync(stepsFile, "utf8"));

async function target() {
  for (let i = 0; i < 60; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
      const page = list.find((t) => t.type === "page");
      if (page) return page.webSocketDebuggerUrl;
    } catch {}
    await new Promise((r) => setTimeout(r, 500));
  }
  throw new Error("no page on the debugging port");
}

const ws = new WebSocket(await target());
await new Promise((ok, fail) => {
  ws.onopen = ok;
  ws.onerror = fail;
});
let id = 0;
const waiting = new Map();
ws.onmessage = (m) => {
  const msg = JSON.parse(m.data);
  if (msg.id && waiting.has(msg.id)) {
    waiting.get(msg.id)(msg);
    waiting.delete(msg.id);
  }
};
const send = (method, params = {}) =>
  new Promise((ok) => {
    id += 1;
    waiting.set(id, ok);
    ws.send(JSON.stringify({ id, method, params }));
  });

let failed = false;
let last = null;
for (const s of steps) {
  if (s.wait) await new Promise((r) => setTimeout(r, s.wait * 1000));
  // any DevTools call, e.g. Page.addScriptToEvaluateOnNewDocument to catch errors from the first render
  if (s.cdp) {
    const r = await send(s.cdp, s.params ?? {});
    if (r.error) {
      failed = true;
      console.log(`FAIL ${s.name ?? s.cdp}: ${JSON.stringify(r.error)}`);
    } else console.log(`ok   ${s.name ?? s.cdp}`);
  }
  if (s.js) {
    const r = await send("Runtime.evaluate", {
      expression: `(async () => { ${s.js} })()`,
      awaitPromise: true,
      returnByValue: true,
    });
    const ex = r.result?.exceptionDetails;
    if (ex) {
      failed = true;
      console.log(`FAIL ${s.name ?? "step"}: ${ex.exception?.description ?? ex.text}`);
    } else {
      last = r.result?.result?.value;
      console.log(`ok   ${s.name ?? "step"}: ${JSON.stringify(last)}`);
    }
  }
  // a request from outside the page (the page's CSP allows only the app's own channel)
  if (s.fetch) {
    const url = s.fetch.replace("$last", String(last));
    try {
      const res = await fetch(url, { method: s.method ?? "GET", headers: { ...(s.range ? { Range: s.range } : {}), ...(s.headers ?? {}) }, body: s.body });
      const buf = Buffer.from(await res.arrayBuffer());
      console.log(`ok   ${s.name ?? "fetch"}: ${res.status} ${buf.length} bytes ${buf.subarray(0, 120).toString("latin1").replace(/[^ -~]/g, ".")}`);
    } catch (e) {
      failed = true;
      console.log(`FAIL ${s.name ?? "fetch"}: ${e}`);
    }
  }
  if (s.shot) {
    const r = await send("Page.captureScreenshot", { format: "png" });
    writeFileSync(join(outDir, `${s.shot}.png`), Buffer.from(r.result.data, "base64"));
    console.log(`shot ${s.shot}`);
  }
}
ws.close();
process.exit(failed ? 1 : 0);
