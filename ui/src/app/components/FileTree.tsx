// The file tree with checkboxes. The grouping logic comes from rqbit's FileListInput; the look,
// progress per file and folder totals are BoltTorrent's.

import { useMemo, useState } from "react";
import { bytes, percent } from "../format";
import { L } from "../i18n";
import { Check, G, Icon } from "./ui";

export interface TreeFile {
  index: number;
  path: string[];
  length: number;
  /** null when progress does not apply (choosing files before adding). */
  have: number | null;
  /** air before adding: is the file on disk with the right size */
  status?: "ok" | "missing" | "size";
}

interface Node {
  id: string;
  name: string;
  dirs: Node[];
  files: TreeFile[];
}

function build(files: TreeFile[]): Node {
  const inner = (name: string, id: string, list: TreeFile[], depth: number): Node => {
    const direct: TreeFile[] = [];
    const groups = new Map<string, TreeFile[]>();
    for (const f of list) {
      if (depth === f.path.length - 1) direct.push(f);
      else {
        const k = f.path[depth];
        groups.set(k, [...(groups.get(k) ?? []), f]);
      }
    }
    direct.sort((a, b) => a.path[depth].localeCompare(b.path[depth], "ru", { numeric: true }));
    const names = [...groups.keys()].sort((a, b) => a.localeCompare(b, "ru", { numeric: true }));
    return {
      name,
      id,
      dirs: names.map((k, i) => inner(k, `${id}.${i}`, groups.get(k)!, depth + 1)),
      files: direct,
    };
  };
  return inner("", "root", files, 0);
}

const all = (n: Node): TreeFile[] => [...n.dirs.flatMap(all), ...n.files];

function Folder({
  node,
  selected,
  setSelected,
  depth,
  editable,
  action,
}: {
  node: Node;
  selected: Set<number> | null;
  setSelected: (s: Set<number>) => void;
  depth: number;
  editable: boolean;
  action?: (f: TreeFile) => React.ReactNode;
}) {
  const [open, setOpen] = useState(depth < 2);
  const files = useMemo(() => all(node), [node]);
  const on = selected ? files.filter((f) => selected.has(f.index)) : files;
  const size = on.reduce((a, f) => a + f.length, 0);
  const have = on.reduce((a, f) => a + (f.have ?? 0), 0);
  const showProgress = files.some((f) => f.have != null);
  const toggle = (v: boolean) => {
    if (!selected) return;
    const next = new Set(selected);
    files.forEach((f) => (v ? next.add(f.index) : next.delete(f.index)));
    setSelected(next);
  };
  return (
    <div className="ft-d">
      <div className="ft-row ft-dir" style={{ paddingLeft: depth * 18 }}>
        <button className="ft-tw" onClick={() => setOpen(!open)} aria-expanded={open} aria-label={open ? L("Collapse", "Свернуть") : L("Expand", "Развернуть")}>
          <Icon g={open ? G.chevronDown : G.chevronRight} />
        </button>
        {editable && selected ? (
          <Check
            checked={on.length === files.length}
            mixed={on.length > 0}
            onChange={toggle}
            label={<><Icon g={G.folder} className="ft-fi" /> {node.name}</>}
          />
        ) : (
          <span className="ft-name">
            <Icon g={G.folder} className="ft-fi" /> {node.name}
          </span>
        )}
        <span className="ft-sz">
          {showProgress && size > 0 ? `${percent(have / size)} · ` : ""}
          {bytes(size)}
        </span>
      </div>
      {open && (
        <>
          {node.dirs.map((d) => (
            <Folder key={d.id} node={d} selected={selected} setSelected={setSelected} depth={depth + 1} editable={editable} action={action} />
          ))}
          {node.files.map((f) => (
            <File key={f.index} f={f} selected={selected} setSelected={setSelected} depth={depth + 1} editable={editable} action={action} />
          ))}
        </>
      )}
    </div>
  );
}

function File({
  f,
  selected,
  setSelected,
  depth,
  editable,
  action,
}: {
  f: TreeFile;
  selected: Set<number> | null;
  setSelected: (s: Set<number>) => void;
  depth: number;
  editable: boolean;
  action?: (f: TreeFile) => React.ReactNode;
}) {
  const name = f.path[f.path.length - 1];
  const on = !selected || selected.has(f.index);
  const share = f.have != null && f.length ? f.have / f.length : null;
  return (
    <div className={`ft-row${on ? "" : " ft-off"}`} style={{ paddingLeft: depth * 18 + 24 }}>
      {editable && selected ? (
        <Check
          checked={on}
          onChange={(v) => {
            const next = new Set(selected);
            if (v) next.add(f.index);
            else next.delete(f.index);
            setSelected(next);
          }}
          label={name}
        />
      ) : (
        <span className="ft-name">{name}</span>
      )}
      {f.status && f.status !== "ok" && (
        <span className="ft-bad">{f.status === "missing" ? L("missing on disk", "нет на диске") : L("size differs", "другой размер")}</span>
      )}
      {share != null && on && (
        <span className="ft-p" title={percent(share)}>
          <b style={{ width: `${share * 100}%` }} className={share >= 1 ? "full" : ""} />
        </span>
      )}
      {action?.(f)}
      <span className="ft-sz">{bytes(f.length)}</span>
    </div>
  );
}

/**
 * `selected` null means "all files, not editable". A single top folder is unwrapped, so a torrent
 * with one folder does not start with a lone row.
 */
export function FileTree({
  files,
  selected,
  setSelected,
  editable = true,
  action,
}: {
  files: TreeFile[];
  selected: Set<number> | null;
  setSelected: (s: Set<number>) => void;
  editable?: boolean;
  action?: (f: TreeFile) => React.ReactNode;
}) {
  const root = useMemo(() => build(files), [files]);
  const top = root.files.length === 0 && root.dirs.length === 1 ? root.dirs[0] : root;
  return (
    <div className="ft" role="tree">
      {top.dirs.map((d) => (
        <Folder key={d.id} node={d} selected={selected} setSelected={setSelected} depth={0} editable={editable} action={action} />
      ))}
      {top.files.map((f) => (
        <File key={f.index} f={f} selected={selected} setSelected={setSelected} depth={0} editable={editable} action={action} />
      ))}
    </div>
  );
}
