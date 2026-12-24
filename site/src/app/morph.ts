// Makes a drawn part say what it would say now, and touches only what differs. Whatever is pointed at, pressed or focused stays the same element, and a bar goes on from where it stands.
const said = new WeakMap<Node, Record<string, string>>(); // what the program said there, before the page turned it into another language

export function morph(old: Element, now: Element) {
  const had = said.get(old) ?? {};
  for (const { name, value } of [...now.attributes]) if ((had[name] ?? old.getAttribute(name)) !== value) { old.setAttribute(name, value); had[name] = value; }
  for (const { name } of [...old.attributes]) if (!now.hasAttribute(name)) { old.removeAttribute(name); delete had[name]; }
  said.set(old, had);
  const a = [...old.childNodes], b = [...now.childNodes];
  b.forEach((n, i) => {
    const o = a[i];
    if (!o) old.append(n); else if (o.nodeName !== n.nodeName) o.replaceWith(n); else if (n.nodeType === 1) morph(o as Element, n as Element);
    else { const t = (n as Text).data; if ((said.get(o)?.t ?? (o as Text).data) !== t) (o as Text).data = t; said.set(o, { t }); }
  });
  a.slice(b.length).forEach((o) => o.remove());
}
export const parse = (html: string) => { const t = document.createElement('template'); t.innerHTML = html; return [...t.content.children]; };
/** The same for the children of a list, each found again by its data-id. `keep`: children that are no part of it, such as the head of a table */
export function morphList(list: Element, html: string, keep = '') {
  const have = new Map([...list.children].map((c) => [(c as HTMLElement).dataset.id, c])); let at: Element | null = [...list.children].filter((c) => keep && c.matches(keep)).pop() ?? null; const next = new Set<Element>();
  for (const n of parse(html)) { const id = (n as HTMLElement).dataset.id, o = id ? have.get(id) : undefined, e = o ?? n; if (o) morph(o, n); const place: Element | null = at ? at.nextElementSibling : list.firstElementChild; if (place !== e) list.insertBefore(e, place); next.add(e); at = e; }
  for (const c of [...list.children]) if (!next.has(c) && !(keep && c.matches(keep))) c.remove();
}
