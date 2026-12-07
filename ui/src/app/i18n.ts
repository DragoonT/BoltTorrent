// Two languages: English (the default) and Russian. Each text sits next to its use as a pair,
// L("English", "Русский"), so a change never leaves one language behind.

export type Lang = "en" | "ru";

const KEY = "bolttorrent.lang";
let current: Lang = localStorage.getItem(KEY) === "ru" ? "ru" : "en";

export const lang = (): Lang => current;

/** Changes the language; Settings reloads the page after it so every text is drawn again. */
export function setLang(next: Lang, persist = true) {
  current = next;
  if (persist) localStorage.setItem(KEY, next);
  document.documentElement.lang = next;
}

document.documentElement.lang = current;

/** The text in the current language. */
export const L = (en: string, ru: string): string => (current === "ru" ? ru : en);

const rules = { en: new Intl.PluralRules("en"), ru: new Intl.PluralRules("ru") };

/**
 * A word for a count: plural(3, ["peer", "peers"], ["пир", "пира", "пиров"]) → "peers".
 * Russian takes the forms for one, few and many.
 */
export function plural(n: number, en: [string, string], ru: [string, string, string]): string {
  if (current === "ru") {
    const r = rules.ru.select(n);
    return r === "one" ? ru[0] : r === "few" ? ru[1] : ru[2];
  }
  return rules.en.select(n) === "one" ? en[0] : en[1];
}

/** "3 peers" / "3 пира". */
export const count = (n: number, en: [string, string], ru: [string, string, string]) => `${n} ${plural(n, en, ru)}`;
