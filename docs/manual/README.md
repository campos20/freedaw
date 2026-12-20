# FreeDAW user manual

Read it online:

- [English](en/README.md): <https://campos20.github.io/freedaw/manual/>
- [Português (Brasil)](pt-br/README.md): <https://campos20.github.io/freedaw/manual/pt-br/>

The app's **User manual** link (About) opens the manual in the interface language.

## How it's built

The online manual is built with VitePress (`.vitepress/config.mts`): `pnpm manual:dev` previews it,
and GitHub Pages publishes it with the web edition. Each language's sidebar comes from the
**Contents** list in its `README.md`. Pages have the same file names in every language, so the
language switch lands on the same page.

Keep the languages in step: a change to one page changes it in every language. Link to headings
with GitHub's anchors, which the site uses too: lowercase, punctuation dropped, accents kept, spaces
as hyphens (`## Calibração de latência` is `#calibração-de-latência`). The build fails on links to missing
pages, and `pnpm e2e:pages` opens every page of every language.

To add a language:

1. Write every page in `docs/manual/<path>/`. The folder is named as the URL, in lowercase
   (`pt-br`): VitePress's search tells languages apart by this folder name.
2. Add its UI locale to `apps/web/playwright.manual.config.ts`, give the scene its names in
   `apps/web/manual/screenshots.spec.ts`, and run `pnpm manual:screenshots`. Images go to
   `images/<locale>/` (`images/pt-BR`).
3. Add an entry to `LANGUAGES` in `.vitepress/config.mts`, with the theme's labels in that language.
4. Map the UI locale to its manual in `manualUrl` (`packages/ui/src/app/updates.ts`).

To help translate the app or the manual, see
[Translating FreeDAW](../../packages/ui/src/i18n/README.md).
