// The online user manual, built with VitePress from docs/manual/<locale>/*.md:
//   pnpm manual:dev     local preview at http://localhost:5174/manual/
//   pnpm manual:build   static site in docs/manual/.vitepress/dist
// GitHub Pages serves it at <site>/manual/ next to the web edition (.github/workflows/pages.yml
// sets BASE_PATH). The site must stay self-contained (no fonts, scripts or images from other
// origins): once the web edition has run, its cross-origin-isolation service worker
// (apps/web/public/coi-sw.js) also covers the manual and would block them.
import { readFileSync } from "node:fs";
import { defineConfig, type DefaultTheme } from "vitepress";

const REPO = "https://github.com/campos20/freedaw";
/** The web edition. A full URL: VitePress would put links starting with "/" under the manual. */
const APP = "https://campos20.github.io/freedaw/";

interface Language {
  /**
   * Source folder under docs/manual. Except for the default language it must equal `path`:
   * VitePress's search picks a page's language from its source path, case-sensitively.
   */
  dir: string;
  /** URL prefix under /manual/ ("" for the default language). */
  path: string;
  label: string;
  lang: string;
  title: string;
  /** The heading of the README.md list the sidebar is read from. */
  contents: string;
  openApp: string;
  /** The theme's own labels; English when left out. */
  theme?: DefaultTheme.Config;
  search?: DefaultTheme.LocalSearchOptions["translations"];
}

/** Manual languages. A language goes here once all its pages exist. */
const LANGUAGES: Language[] = [
  {
    dir: "en",
    path: "",
    label: "English",
    lang: "en-US",
    title: "FreeDAW manual",
    contents: "Contents",
    openApp: "Open FreeDAW",
  },
  {
    dir: "pt-br",
    path: "pt-br",
    label: "Português (Brasil)",
    lang: "pt-BR",
    title: "Manual do FreeDAW",
    contents: "Conteúdo",
    openApp: "Abrir o FreeDAW",
    theme: {
      outline: { level: [2, 3], label: "Nesta página" },
      docFooter: { prev: "Página anterior", next: "Próxima página" },
      darkModeSwitchLabel: "Aparência",
      lightModeSwitchTitle: "Mudar para o tema claro",
      darkModeSwitchTitle: "Mudar para o tema escuro",
      sidebarMenuLabel: "Menu",
      returnToTopLabel: "Voltar ao topo",
      langMenuLabel: "Mudar idioma",
      skipToContentLabel: "Pular para o conteúdo",
      notFound: {
        title: "PÁGINA NÃO ENCONTRADA",
        quote: "Esta página não existe ou mudou de lugar.",
        linkLabel: "ir para o início",
        linkText: "Voltar ao início",
      },
    },
    search: {
      button: { buttonText: "Pesquisar", buttonAriaLabel: "Pesquisar" },
      modal: {
        displayDetails: "Mostrar lista detalhada",
        resetButtonTitle: "Limpar a pesquisa",
        backButtonTitle: "Fechar a pesquisa",
        noResultsText: "Nenhum resultado para",
        footer: {
          selectText: "selecionar",
          selectKeyAriaLabel: "enter",
          navigateText: "navegar",
          navigateUpKeyAriaLabel: "seta para cima",
          navigateDownKeyAriaLabel: "seta para baixo",
          closeText: "fechar",
          closeKeyAriaLabel: "esc",
        },
      },
    },
  },
];

/**
 * Heading anchors as GitHub makes them (lowercase, punctuation dropped, spaces to dashes, accents
 * kept), so one link works on GitHub and on the site. scripts/manual.test.mjs checks links this way.
 */
function slugify(heading: string): string {
  return heading
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s-]/gu, "")
    .replace(/\s/g, "-");
}

/** A language's URL prefix inside the site, for links ("/" or "/pt-br/"). */
const prefix = (l: Language) => (l.path ? `/${l.path}/` : "/");

/** The sidebar, from the numbered list under the "Contents" heading of the language's README.md. */
function sidebar(dir: string, contents: string, prefix: string): DefaultTheme.SidebarItem[] {
  const readme = readFileSync(new URL(`../${dir}/README.md`, import.meta.url), "utf8");
  const section = readme.split(new RegExp(`^## ${contents}$`, "m"))[1]?.split(/^## /m)[0] ?? "";
  const items = [...section.matchAll(/^\d+\. \[([^\]]+)\]\(([^)]+)\.md\)/gm)].map(([, text, page]) => ({
    text: text!,
    link: `${prefix}${page}`,
  }));
  if (!items.length) throw new Error(`docs/manual/${dir}/README.md has no "## ${contents}" list`);
  return items;
}

export default defineConfig({
  base: `${process.env.BASE_PATH ?? "/"}manual/`,
  // docs/manual/README.md lists the languages for readers browsing the repository.
  srcExclude: ["README.md"],
  rewrites: Object.fromEntries(
    LANGUAGES.flatMap((l) => {
      const to = l.path ? `${l.path}/` : "";
      return [
        [`${l.dir}/README.md`, `${to}index.md`],
        [`${l.dir}/:page`, `${to}:page`],
      ];
    }),
  ),
  lastUpdated: false,
  markdown: { anchor: { slugify }, headers: { slugify } },
  // The web edition's icon, served next to the manual.
  head: [
    ["link", { rel: "icon", type: "image/svg+xml", href: `${process.env.BASE_PATH ?? "/"}favicon.svg` }],
  ],
  locales: Object.fromEntries(
    LANGUAGES.map((l) => [
      l.path || "root",
      {
        label: l.label,
        lang: l.lang,
        title: l.title,
        link: prefix(l),
        themeConfig: {
          ...l.theme,
          nav: [{ text: l.openApp, link: APP, target: "_self" }],
          sidebar: sidebar(l.dir, l.contents, prefix(l)),
        },
      },
    ]),
  ),
  themeConfig: {
    socialLinks: [{ icon: "github", link: REPO }],
    search: {
      provider: "local",
      options: {
        locales: Object.fromEntries(
          LANGUAGES.filter((l) => l.search).map((l) => [l.path || "root", { translations: l.search! }]),
        ),
      },
    },
    outline: { level: [2, 3] },
  },
});
