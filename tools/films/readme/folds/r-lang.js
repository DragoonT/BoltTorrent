// In your language: the row says itself in another one, and comes back to English.
{
  const D = 24, T = [3, 5.4, 7.8, 10.2, 13, 15.6, 18.2, 20.8], NAME = ["In your language", "На вашем языке", "Dans votre langue", "Nella tua lingua", "A te nyelveden", "W twoim języku", "No seu idioma", "使用你的语言"], WHO = ["English", "Русский", "Français", "Italiano", "Magyar", "Polski", "Português", "简体中文"], AT = [1, 2, 3, 4, 5, 6, 7, 0], list = L => [[L[0]], ...T.map((q, i) => [q, L[AT[i]]])];
  rowFilm({ title: "In your language: English, Russian, French, Italian, Hungarian, Polish, Portuguese, Chinese", dur: D, calm: 1, draw(g, t) {
    prow(g, t, { n: "", sub: PHONE ? "One file per language" : "Eight so far. One more is one file, and anybody can send it", sign: [[0, "languages", C.t2]], right: list(WHO), rc: () => C.text }); fig(g, list(NAME), t - .1, 33, RC - 4, 13.5, C.text, { w: 600, track: -.006 });
  } });
}
