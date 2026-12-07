import { useEffect, useState } from "react";
import type { Kind, Source, ThemePref } from "./api/types";
import { Details } from "./components/Details";
import { Create } from "./components/Create";
import { Gate, linkSource } from "./components/Gate";
import { Logs } from "./components/Logs";
import { Rss } from "./components/Rss";
import { Search } from "./components/Search";
import { Hero } from "./components/Hero";
import { List } from "./components/List";
import { AddPeersDialog, PlayerDialog, RemoveDialog, Toasts } from "./components/Overlays";
import { Settings } from "./components/Settings";
import { StatusBar } from "./components/StatusBar";
import { Side } from "./components/Side";
import { TitleBar } from "./components/TitleBar";
import { duration } from "./format";
import { L } from "./i18n";
import { act, getApi, useStore } from "./store";

function useDark(pref: ThemePref | undefined): boolean {
  const mq = window.matchMedia("(prefers-color-scheme: dark)");
  const [sys, setSys] = useState(mq.matches);
  useEffect(() => {
    const f = (e: MediaQueryListEvent) => setSys(e.matches);
    mq.addEventListener("change", f);
    return () => mq.removeEventListener("change", f);
  }, [mq]);
  return pref === "dark" ? true : pref === "light" ? false : sys;
}

/** Turns dropped paths, pasted text or command-line items into an add gate. */
function sourceOf(item: string): Source | null {
  const s = item.trim();
  const link = linkSource(s);
  if (link) return link;
  if (/\.torrent$/i.test(s)) return { file: s };
  return null;
}

function useShortcuts() {
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      const st = useStore.getState();
      const typing =
        e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLSelectElement;
      const modal = !!document.querySelector(".dlg-wrap, .menu");
      const mod = e.ctrlKey || e.metaKey;
      if (mod && (e.key === "1" || e.key === "2") && !modal) {
        e.preventDefault();
        st.setMode(e.key === "1" ? "air" : "intake");
      } else if (mod && (e.key === "o" || e.key === "щ" || e.key === "n" || e.key === "т") && !modal) {
        e.preventDefault();
        st.openGate({ kind: st.mode, source: null });
      } else if (mod && (e.key === "f" || e.key === "а") && !modal) {
        e.preventDefault();
        const el = document.querySelector<HTMLInputElement>("[data-search]");
        el?.focus();
        el?.select();
      } else if (mod && (e.key === "l" || e.key === "д") && !e.shiftKey && !modal) {
        e.preventDefault();
        st.openLogs(true);
      } else if (mod && (e.key === "," || e.key === "б") && !modal) {
        e.preventDefault();
        st.openSettings(true);
      } else if (e.key === "Escape" && !modal && !typing) {
        if (st.details) st.openDetails(null);
        else if (st.brush) st.setBrush(null);
      } else if (mod && e.shiftKey && (e.key === "L" || e.key === "Д")) {
        // demo only: drop or bring back the adapter to see the window react
        const api = getApi() as unknown as { toggleAdapter?: () => void };
        api.toggleAdapter?.();
      } else if (!typing && !modal && e.key.length === 1 && !mod && document.activeElement === document.body) {
        // typing anywhere starts a search
        const el = document.querySelector<HTMLInputElement>("[data-search]");
        if (el && /\S/.test(e.key)) el.focus();
      }
    };
    const paste = (e: ClipboardEvent) => {
      const typing = e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement;
      if (typing || document.querySelector(".dlg-wrap")) return;
      const text = e.clipboardData?.getData("text") ?? "";
      const src = sourceOf(text);
      if (src) {
        e.preventDefault();
        // the tab decides the network: a link pasted on Air is resolved only through the adapter
        useStore.getState().openGate({ kind: useStore.getState().mode, source: src });
      }
    };
    window.addEventListener("keydown", key);
    window.addEventListener("paste", paste);
    return () => {
      window.removeEventListener("keydown", key);
      window.removeEventListener("paste", paste);
    };
  }, []);
}

function useIncoming() {
  useEffect(() => {
    const api = getApi();
    const take = (items: string[]) => {
      const st = useStore.getState();
      const sources = items.map(sourceOf).filter((s): s is Source => !!s);
      if (sources.length === 0) {
        if (items.length) st.toast(L("Drop a .torrent file or a magnet link", "Перетащите .torrent-файл или magnet-ссылку"), "info");
        return;
      }
      if (sources.length > 1 || st.gate) st.toast(
          L(`Adding ${sources.length} one by one, after the current window`, `Добавим по очереди: ${sources.length} — после текущего окна`),
          "info",
        );
      st.receive(sources);
    };
    const offDrop = api.onDrop(take);
    const offOpen = api.onOpen(take);
    let countdown: number | null = null;
    const offAfter = api.onAfterDone(({ action, seconds }) => {
      const st = useStore.getState();
      if (seconds === 0) {
        if (countdown != null) st.dismiss(countdown);
        countdown = null;
        st.toast(
          L("Countdown cancelled: a new download started. BoltTorrent waits for it too.", "Отсчёт отменён: началась новая загрузка. Подождём и её."),
          "info",
        );
        return;
      }
      countdown = st.toast(
        L(
          `All downloaded. The computer ${action === "sleep" ? "goes to sleep" : "shuts down"} in ${duration(seconds)}.`,
          `Всё скачано. Через ${duration(seconds)} компьютер ${action === "sleep" ? "уснёт" : "выключится"}.`,
        ),
        "info",
        { ttl: seconds, action: { label: L("Cancel", "Отменить"), run: () => act(L("Couldn't cancel", "Не удалось отменить"), () => api.cancelAfterDone()) } },
      );
    });
    return () => {
      offDrop();
      offOpen();
      offAfter();
    };
  }, []);
}

/** The demo reads what to show from the address, for screenshots: #mode=intake&open=gate… */
function useDemoHash() {
  useEffect(() => {
    const api = getApi();
    if (!api.demo) return;
    const p = new URLSearchParams(location.hash.replace(/^#/, ""));
    const st = useStore.getState();
    if (location.hash) st.setMode((p.get("mode") as Kind | null) ?? "air");
    const open = p.get("open");
    const later = (f: () => void) => setTimeout(f, 300);
    later(() => {
      const s = useStore.getState();
      const list = s.snap?.torrents.filter((t) => t.kind === s.mode) ?? [];
      const pickName = p.get("pick");
      const t = list.find((x) => (pickName ? x.name.toLowerCase().includes(pickName.toLowerCase()) : x.state !== "error")) ?? list[0];
      if (t) s.select(t.info_hash);
      if (open === "details" && t) s.openDetails(t.info_hash);
      if (open === "gate")
        s.openGate({
          kind: s.mode,
          source: p.get("src") === "none" ? null : { file: "C:\\Users\\you\\Downloads\\Fedora-Workstation-Live-43.torrent" },
        });
      if (open === "settings") s.openSettings(true);
      if (open === "logs") s.openLogs(true);
      if (open === "rss") s.openRss(true);
      if (open === "search") s.openSearch(true);
      if (open === "create") s.openCreate(true);
      if (open === "player" && t) s.play({ hash: t.info_hash, index: 0, name: L("01 — part 1.mkv", "01 — часть 1.mkv") });
      if (open === "addpeers" && t) s.askAddPeers(t.info_hash);
      s.setView(p.get("view") === "table" ? "table" : "rows");
      const bulk = Number(p.get("bulk") ?? 0);
      if (bulk) s.setPicked(list.filter((x) => x.state !== "error").slice(0, bulk).map((x) => x.info_hash));
      if (open === "remove" && t) s.askRemove(t.info_hash);
      const brush = p.get("brush");
      if (brush && s.history) {
        const [a, b] = brush.split("-").map(Number);
        s.setBrush({ from: s.history.end_unix - a * 60, to: s.history.end_unix - b * 60 });
      }
      const tab = p.get("tab");
      if (tab) setTimeout(() => document.querySelector<HTMLElement>(`.dr-tabs button:nth-child(${tab})`)?.click(), 100);
    });
  }, []);
}

export function App() {
  const mode = useStore((s) => s.mode);
  const snap = useStore((s) => s.snap);
  const app = useStore((s) => s.app);
  const view = useStore((s) => s.view);
  const sideOpen = useStore((s) => s.sideOpen);
  const dark = useDark(app?.theme);
  useShortcuts();
  useIncoming();
  useDemoHash();

  useEffect(() => {
    // every color flips at once: suppress transitions for that frame so nothing smears
    const root = document.documentElement;
    root.classList.add("no-anim");
    root.classList.toggle("dark", dark);
    root.classList.toggle("light", !dark);
    void root.offsetHeight;
    const id = requestAnimationFrame(() => root.classList.remove("no-anim"));
    return () => cancelAnimationFrame(id);
  }, [dark]);
  // on the root, so dialogs and menus (rendered outside .app) take the tab's color too
  useEffect(() => {
    document.documentElement.classList.toggle("mode-air", mode === "air");
    document.documentElement.classList.toggle("mode-intake", mode === "intake");
  }, [mode]);

  return (
    <div className="app">
      <TitleBar />
      {snap ? (
        <>
          <Hero />
          <main className={`lower${view === "table" ? " lower-t" : ""}`}>
            <List />
            {(view === "rows" || sideOpen) && <Side />}
          </main>
          <Details />
          <StatusBar />
        </>
      ) : (
        <div className="boot">{L("Starting…", "Запуск…")}</div>
      )}
      <Gate />
      <Settings />
      <Create />
      <Logs />
      <Rss />
      <Search />
      <PlayerDialog />
      <AddPeersDialog />
      <RemoveDialog />
      <Toasts />
    </div>
  );
}
