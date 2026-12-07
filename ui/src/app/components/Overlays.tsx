import { useEffect, useState } from "react";
import { bytes, count } from "../format";
import { act, getApi, useStore } from "../store";
import { Dialog } from "./Dialog";
import { Button, Check, G, Icon, IconButton } from "./ui";

export function RemoveDialog() {
  const api = getApi();
  const hashes = useStore((s) => s.removing);
  const askRemove = useStore((s) => s.askRemove);
  const setPicked = useStore((s) => s.setPicked);
  const snap = useStore((s) => s.snap);
  const toast = useStore((s) => s.toast);
  const [withFiles, setWithFiles] = useState(false);
  useEffect(() => setWithFiles(false), [hashes]);
  const list = (snap?.torrents ?? []).filter((t) => hashes?.includes(t.info_hash));
  if (!hashes || list.length === 0) return null;
  const air = list.every((t) => t.kind === "air");
  const one = list.length === 1 ? list[0] : null;
  const name = one ? `«${one.name}»` : count(list.length, "раздачу", "раздачи", "раздач");
  const close = () => askRemove(null);
  const intakeBytes = list.filter((t) => t.kind === "intake").reduce((a, t) => a + t.progress_bytes, 0);
  return (
    <Dialog
      open
      onClose={close}
      width={500}
      title={
        air
          ? `Убрать ${name} из Эфира?`
          : withFiles
            ? `Удалить ${name} вместе с файлами?`
            : `Убрать ${name} из списка?`
      }
      footer={
        <>
          <Button onClick={close}>Отмена</Button>
          <Button
            variant={withFiles ? "danger" : "primary"}
            icon={G.delete}
            onClick={async () => {
              close();
              setPicked([]);
              let failed = 0;
              for (const t of list) {
                const ok = await act(`Не удалось убрать «${t.name}»`, async () => {
                  await api.remove(t.info_hash, t.kind === "intake" && withFiles);
                  return true;
                });
                if (!ok) failed += 1;
              }
              const done = list.length - failed;
              if (done) toast(withFiles ? `Удалено с файлами: ${done}` : `Убрано из списка: ${done}`, "ok");
            }}
          >
            {withFiles ? "Удалить с файлами" : "Убрать"}
          </Button>
        </>
      }
    >
      {one && <p className="dlg-sub2">{one.name}</p>}
      {air ? (
        <p className="dlg-p">
          Раздача остановится. Файлы {one ? <>в <b>{one.folder}</b></> : null} останутся на месте — BoltTorrent их никогда
          не удаляет. Счётчик отданного пропадёт.
        </p>
      ) : (
        <>
          <p className="dlg-p">
            Загрузки остановятся и пропадут из списка. Уже скачанное ({bytes(intakeBytes)}) останется на диске, если не
            отметить ниже.{list.some((t) => t.kind === "air") ? " Файлы раздач Эфира не удаляются никогда." : ""}
          </p>
          <Check
            checked={withFiles}
            onChange={setWithFiles}
            label={`Удалить и скачанные файлы (${bytes(intakeBytes)}) — без корзины, вернуть будет нельзя`}
          />
        </>
      )}
    </Dialog>
  );
}

export function AddPeersDialog() {
  const api = getApi();
  const hash = useStore((s) => s.addPeersFor);
  const ask = useStore((s) => s.askAddPeers);
  const toast = useStore((s) => s.toast);
  const t = useStore((s) => s.snap?.torrents.find((x) => x.info_hash === s.addPeersFor) ?? null);
  const [text, setText] = useState("");
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    setText("");
    setError(null);
  }, [hash]);
  if (!hash || !t) return null;
  const lines = text
    .split(/[\s,;]+/)
    .map((l) => l.trim())
    .filter(Boolean);
  const submit = async () => {
    const bad = lines.filter((l) => !/^(\[[0-9a-f:]+\]|[0-9.]+):\d{1,5}$/i.test(l));
    if (lines.length === 0 || bad.length) {
      setError(
        lines.length === 0
          ? "Впишите хотя бы один адрес в виде 1.2.3.4:51413."
          : `Не похоже на адрес: ${bad.slice(0, 3).join(", ")}. Нужен вид 1.2.3.4:51413 или [2001:db8::1]:51413.`,
      );
      return;
    }
    const n = await act("Не удалось добавить пиров", () => api.addPeers(hash, lines));
    if (n === undefined) return;
    ask(null);
    toast(`Пиров принято: ${n} из ${lines.length}. Соединение пойдёт через адаптер.`, "ok");
  };
  return (
    <Dialog
      open
      onClose={() => ask(null)}
      width={480}
      title="Добавить пиров"
      sub={t.name}
      footer={
        <>
          <Button onClick={() => ask(null)}>Отмена</Button>
          <Button variant="primary" icon={G.people} onClick={submit}>
            Добавить пиров
          </Button>
        </>
      }
    >
      <label className="field">
        <span>Адреса, по одному в строке</span>
        <textarea
          value={text}
          rows={6}
          spellCheck={false}
          placeholder={"203.0.113.7:51413\n[2001:db8::1]:6881"}
          aria-invalid={!!error}
          aria-describedby={error ? "peers-err" : "peers-hint"}
          onChange={(e) => {
            setText(e.target.value);
            setError(null);
          }}
        />
      </label>
      {error ? (
        <p id="peers-err" className="field-err">
          {error}
        </p>
      ) : (
        <p id="peers-hint" className="cs">
          Пригодится, если трекер молчит, а адрес пира известен. Подключение идёт только через адаптер.
        </p>
      )}
    </Dialog>
  );
}

/** Plays a file of a torrent inside the window; the stream fetches the needed pieces first. */
export function PlayerDialog() {
  const api = getApi();
  const player = useStore((s) => s.player);
  const play = useStore((s) => s.play);
  const [url, setUrl] = useState<string | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  useEffect(() => {
    setUrl(null);
    setFailed(null);
    if (!player) return;
    api.streamUrl(player.hash, player.index).then(
      (u) => (u ? setUrl(u) : setFailed("В демонстрационном режиме видео нет: здесь нет настоящего движка.")),
      (e) => setFailed(String(e)),
    );
  }, [player]); // eslint-disable-line react-hooks/exhaustive-deps
  if (!player) return null;
  const audio = /\.(mp3|flac|m4a|ogg|opus|wav|aac)$/i.test(player.name);
  return (
    <Dialog
      open
      onClose={() => play(null)}
      width={900}
      title={player.name}
      sub="Куски, которые нужны для просмотра, скачиваются первыми. Перемотка работает."
      footer={
        <>
          <Button icon={G.open} onClick={() => act("Не удалось открыть плеер", () => api.openInPlayer(player.hash, player.index))}>
            Открыть в своём плеере
          </Button>
          <Button onClick={() => play(null)}>Закрыть</Button>
        </>
      }
    >
      {failed ? (
        <div className="g-err">
          <Icon g={G.error} />
          <span>{failed}</span>
        </div>
      ) : !url ? (
        <div className="g-wait">Готовим поток…</div>
      ) : audio ? (
        <audio className="player-a" src={url} controls autoPlay onError={() => setFailed("Этот формат окно не играет. Откройте файл в своём плеере.")} />
      ) : (
        <video className="player-v" src={url} controls autoPlay onError={() => setFailed("Этот формат окно не играет (например, MKV с HEVC). Откройте файл в своём плеере.")} />
      )}
    </Dialog>
  );
}

export function Toasts() {
  const toasts = useStore((s) => s.toasts);
  const dismiss = useStore((s) => s.dismiss);
  return (
    <div className="toasts" role="status" aria-live="polite">
      {toasts.map((t) => (
        <div key={t.id} className={`toast toast-${t.tone}`}>
          <Icon g={t.tone === "error" ? G.error : t.tone === "ok" ? G.check : G.info} />
          <span>{t.text}</span>
          {t.action && (
            <Button
              size="sm"
              onClick={() => {
                dismiss(t.id);
                t.action!.run();
              }}
            >
              {t.action.label}
            </Button>
          )}
          <IconButton g={G.cancel} label="Закрыть уведомление" onClick={() => dismiss(t.id)} />
        </div>
      ))}
    </div>
  );
}
