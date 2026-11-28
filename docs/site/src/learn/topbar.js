// The one header of the whole site: the docs (Starlight's Header slot) and the course draw the same markup.
const WORDS = {
  en: { course: 'Course', play: 'Playground', docs: 'Documentation', search: 'Search', placeholder: 'Search the documentation', none: 'Nothing found', theme: 'Switch between light and dark', lang: 'Français', langShort: 'FR', langCode: 'fr', menu: 'Main' },
  fr: { course: 'Cours', play: 'Atelier', docs: 'Documentation', search: 'Rechercher', placeholder: 'Rechercher dans la documentation', none: 'Rien trouvé', theme: 'Passer du clair au sombre', lang: 'English', langShort: 'EN', langCode: 'en', menu: 'Principal' },
};
const ICON = {
  search: '<svg viewBox="0 0 20 20" width="16" height="16" aria-hidden="true"><circle cx="8.5" cy="8.5" r="5.3" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="m12.6 12.6 4.2 4.2" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>',
  theme: '<svg viewBox="0 0 20 20" width="16" height="16" aria-hidden="true"><circle cx="10" cy="10" r="7.2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M10 2.8a7.2 7.2 0 0 1 0 14.4Z" fill="currentColor"/></svg>',
  github: '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path fill="currentColor" d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0 0 16 8c0-4.42-3.58-8-8-8Z"/></svg>',
};
const MARK = '<svg viewBox="0 0 32 32" aria-hidden="true"><path d="M16 1 31 16 16 31 1 16Z" fill="#2f6f8f"/><path d="M16 4 28 16 16 28 4 16Z" fill="#3d8fb8"/><path d="M12 9V23M12 16 19 9M13.5 15 19.5 23" stroke="#fff" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" fill="none"/></svg>';

export function topbar({ base, lang, current, extra = '' }) {
  const w = WORDS[lang];
  const fr = lang === 'fr' ? '/fr' : '';
  const cur = (k) => (current === k ? ' aria-current="page"' : '');
  return `<div class="kv-top">
    <a class="kv-mark" href="${base}${fr}/" aria-label="Kova">${MARK}<span>Kova</span></a>
    <nav class="kv-nav" aria-label="${w.menu}">
      <a href="${base}${fr}/guide/values/" data-nav="docs"${cur('docs')}>${w.docs}</a>
      <a href="${base}${fr}/learn/" data-nav="course"${cur('course')}>${w.course}</a>
      <a href="${base}${fr}/learn/#/play" data-nav="play"${cur('play')}>${w.play}</a>
    </nav>
    ${extra}
    <div class="kv-tools">
      <button class="kv-pill kv-find" type="button" data-find aria-label="${w.search}" title="${w.search} (Ctrl K)">${ICON.search}</button>
      <a class="kv-pill kv-gh" href="https://github.com/Thibault-Savenkoff/kova" aria-label="GitHub" title="GitHub">${ICON.github}</a>
      <a class="kv-pill" data-lang href="#" hreflang="${w.langCode}" aria-label="${w.lang}" title="${w.lang}">${w.langShort}</a>
      <button class="kv-pill" type="button" data-theme aria-label="${w.theme}" title="${w.theme}">${ICON.theme}</button>
    </div>
    <dialog class="kv-search" aria-label="${w.search}">
      <form method="dialog"><input type="search" data-q placeholder="${w.placeholder}" autocomplete="off" spellcheck="false" aria-label="${w.search}" /></form>
      <div class="kv-results" data-results></div>
    </dialog>
  </div>`;
}

// Wires the header found in `root`: theme, language link, search. Safe to call once per page.
let armed = false;
let openIt = () => {};
let swapIt = () => {};
export function wireTopbar(root, { base, lang }) {
  const w = WORDS[lang];
  const html = document.documentElement;
  // theme: the same key as Starlight's own, so a choice made on one page holds on every page
  root.querySelector('[data-theme]').addEventListener('click', () => {
    const next = html.dataset.theme === 'dark' ? 'light' : 'dark';
    html.dataset.theme = next;
    try { localStorage.setItem('starlight-theme', next); } catch {}
  });
  // language: the same page in the other language (the course keeps its lesson)
  const swap = () => {
    const path = location.pathname.slice(base.length) || '/';
    const there = lang === 'fr' ? path.replace(/^\/fr(?=\/|$)/, '') || '/' : '/fr' + path;
    root.querySelector('[data-lang]').href = base + there + location.search + location.hash;
  };
  swap();
  swapIt = swap;
  root.querySelector('[data-lang]').addEventListener('click', () => { try { localStorage.setItem('kova-lang', w.langCode); } catch {} });
  // search: Pagefind's index, built with the site
  const dlg = root.querySelector('dialog');
  const input = root.querySelector('[data-q]');
  const out = root.querySelector('[data-results]');
  let finder, timer, token = 0;
  const open = () => { if (!dlg.open) dlg.showModal(); input.focus(); input.select(); };
  root.querySelector('[data-find]').addEventListener('click', open);
  openIt = open;
  if (!armed) {
    armed = true;
    addEventListener('hashchange', () => swapIt());
    addEventListener('keydown', (e) => {
      const typing = /^(input|textarea|select)$/i.test(e.target.tagName) || e.target.isContentEditable || e.target.closest?.('.cm-editor');
      if ((e.key === 'k' && (e.ctrlKey || e.metaKey)) || (e.key === '/' && !typing && !e.ctrlKey && !e.metaKey)) { e.preventDefault(); openIt(); }
    });
  }
  dlg.addEventListener('click', (e) => { if (e.target === dlg) dlg.close(); });
  const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
  async function run(q) {
    const mine = ++token;
    if (!q.trim()) { out.innerHTML = ''; return; }
    try {
      finder ??= await import(/* @vite-ignore */ `${base}/pagefind/pagefind.js`);
      const found = await finder.search(q);
      const rows = (await Promise.all(found.results.slice(0, 40).map((r) => r.data())))
        .filter((d) => (lang === 'fr') === d.url.startsWith(`${base}/fr/`))
        .slice(0, 8);
      if (mine !== token) return;
      out.innerHTML = rows.length
        ? rows.map((d) => `<a href="${d.url}"><strong>${esc(d.meta.title || d.url)}</strong><span>${d.excerpt}</span></a>`).join('')
        : `<p class="kv-none">${w.none}</p>`;
    } catch {
      out.innerHTML = `<p class="kv-none">${w.none}</p>`;
    }
  }
  input.addEventListener('input', () => { clearTimeout(timer); timer = setTimeout(() => run(input.value), 120); });
  input.addEventListener('keydown', (e) => { if (e.key === 'Enter') out.querySelector('a')?.click(); });
  out.addEventListener('click', () => dlg.close());
}
