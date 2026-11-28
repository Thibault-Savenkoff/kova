import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import { readFileSync } from 'node:fs';
import { unified } from '@astrojs/markdown-remark';

// Kova's colors come from the editor extension's grammar, so the site and the editor agree.
const kova = JSON.parse(readFileSync(new URL('../../editors/vscode/syntaxes/kova.tmLanguage.json', import.meta.url)));
kova.name = 'kova';

// The site is served from GitHub Pages under /kova/. Pages link to each other as `/guide/…`, so
// every such link gets the base in front, wherever it was written.
const base = '/kova';
function withBase() {
  const visit = (node) => {
    const href = node.properties?.href;
    if (typeof href === 'string' && href.startsWith('/') && !href.startsWith('//') && !href.startsWith(base + '/')) {
      node.properties.href = base + href;
    }
    node.children?.forEach(visit);
  };
  return visit;
}

export default defineConfig({
  site: 'https://thibault-savenkoff.github.io',
  base,
  markdown: { processor: unified({ rehypePlugins: [withBase] }) },
  integrations: [
    starlight({
      title: 'Kova',
      defaultLocale: 'root',
      locales: {
        root: { label: 'English', lang: 'en' },
        fr: { label: 'Français', lang: 'fr' },
      },
      logo: { src: './src/assets/kova.svg' },
      customCss: ['./src/styles/kova.css'],
      components: { Header: './src/components/Header.astro' },
      favicon: '/favicon.svg',
      // The language follows the browser, unless the visitor picked one with the header's button.
      head: [{ tag: 'script', content: `try {
  const base = '${base}';
  const stored = localStorage.getItem('kova-lang');
  const want = stored || ((navigator.language || '').toLowerCase().startsWith('fr') ? 'fr' : 'en');
  const path = location.pathname.slice(base.length) || '/';
  const isFr = path === '/fr' || path.startsWith('/fr/');
  if (want === 'fr' && !isFr) location.replace(base + '/fr' + path + location.search + location.hash);
  else if (want === 'en' && isFr) location.replace(base + (path.slice(3) || '/') + location.search + location.hash);
} catch (e) {}` }],
      social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/Thibault-Savenkoff/kova' }],
      expressiveCode: { shiki: { langs: [kova] } },
      sidebar: [
        { label: 'Interactive course', translations: { fr: 'Cours interactif' }, link: '/learn/', attrs: { style: 'font-weight: 650' } },
        { label: 'Getting started', translations: { fr: 'Démarrer' }, items: [{ autogenerate: { directory: 'start' } }] },
        { label: 'Language guide', translations: { fr: 'Guide du langage' }, items: [{ autogenerate: { directory: 'guide' } }] },
        { label: 'Library', translations: { fr: 'Bibliothèque' }, items: [{ autogenerate: { directory: 'library' } }] },
        { label: 'Tools', translations: { fr: 'Outils' }, items: [{ autogenerate: { directory: 'tools' } }] },
      ],
    }),
  ],
});
