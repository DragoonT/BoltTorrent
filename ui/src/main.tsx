import { StrictMode } from "react";
import ReactDOM from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { App } from "./app/App";
import { createMock } from "./app/api/mock";
import { createTauri } from "./app/api/tauri";
import { L, setLang } from "./app/i18n";
import { connect, setApi, useStore } from "./app/store";
import "./app/app.css";
import "./app/features.css";

// Inside the desktop app the engine answers; in a plain browser a demo engine stands in.
setApi(isTauri() ? createTauri() : createMock());

// Demo screenshots pick a language in the address (#lang=ru) without changing the saved choice.
const hashLang = new URLSearchParams(location.hash.slice(1)).get("lang");
if (!isTauri() && (hashLang === "en" || hashLang === "ru")) setLang(hashLang, false);

ReactDOM.createRoot(document.getElementById("app")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);

connect().catch((e) => useStore.getState().toast(L(`The engine did not answer: ${e}`, `Движок не ответил: ${e}`), "error", { ttl: 0 }));

// The window opens hidden; the app shows it once the first frame is painted, so it never flashes
// white (and keeps it hidden when started for a background check).
if (isTauri()) requestAnimationFrame(() => requestAnimationFrame(() => void invoke("ui_ready")));
