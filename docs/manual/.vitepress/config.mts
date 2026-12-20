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

/**
 * Manual languages. `dir` is the source folder under docs/manual, `path` the URL prefix ("" for
 * the default language). A language goes here once all its pages exist; with one entry VitePress
 * shows no language switch.
 */
const LANGUAGES = [
  { dir: "en", path: "", label: "English", lang: "en-US", title: "FreeDAW manual", contents: "Contents" },
] as const;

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
        link: l.path ? `/${l.path}/` : "/",
        themeConfig: {
          sidebar: sidebar(l.dir, l.contents, l.path ? `/${l.path}/` : "/"),
        },
      },
    ]),
  ),
  themeConfig: {
    nav: [{ text: "Open FreeDAW", link: APP, target: "_self" }],
    socialLinks: [{ icon: "github", link: REPO }],
    search: { provider: "local" },
    outline: { level: [2, 3] },
  },
});
