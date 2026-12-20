# FreeDAW user manual

Read it online at <https://campos20.github.io/freedaw/manual/>.

- [English](en/README.md)

The online manual is built with VitePress (`.vitepress/config.mts`): `pnpm manual:dev` previews it,
and GitHub Pages publishes it with the web edition. Each language's sidebar comes from the
**Contents** list in its `README.md`. To publish a new language, add its folder
(`docs/manual/<locale>/`, with every page), its screenshots (add the locale to
`apps/web/playwright.manual.config.ts`) and an entry in `LANGUAGES` in the config; the language
switch appears once there are two.

FreeDAW's interface is also available in Brazilian Portuguese; a Portuguese version of this manual
is planned. To help translate the app or the manual, see
[Translating FreeDAW](../../packages/ui/src/i18n/README.md).
