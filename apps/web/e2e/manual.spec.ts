import { expect, type Page, test } from "@playwright/test";

// The user manual is built into the site only by `pnpm e2e:pages` (as on GitHub Pages).
test.skip(!process.env.E2E_PAGES, "the manual is only built into the Pages build");

/** Opens every page in the sidebar and checks that its screenshots load. */
async function visitAllPages(page: Page, firstPage: string) {
  const sidebar = page.locator(".VPSidebar");
  const titles = await sidebar.getByRole("link").allTextContents();
  expect(titles).toContain(firstPage);
  expect(titles.length).toBeGreaterThanOrEqual(13);
  for (const title of titles) {
    await sidebar.getByRole("link", { name: title, exact: true }).click();
    // Navigation is client-side: wait for the new page before looking at its images.
    await expect(page.locator(".vp-doc h1")).toHaveText(title);
    await expect
      .poll(() =>
        page
          .locator(".vp-doc img")
          .evaluateAll(
            (imgs: HTMLImageElement[]) => imgs.filter((i) => !i.complete || !i.naturalWidth).length,
          ),
      )
      .toBe(0);
  }
}

test("the manual is served next to the app, in both languages, with working pages, images and search", async ({
  page,
}) => {
  // Open the app first: its cross-origin-isolation service worker then also serves the manual,
  // which must still load completely.
  await page.goto("./");
  await expect(page.getByRole("button", { name: "Play" })).toBeVisible();

  const failed: string[] = [];
  page.on("requestfailed", (r) => failed.push(r.url()));
  page.on("response", (r) => r.status() >= 400 && failed.push(`${r.status()} ${r.url()}`));

  await page.goto("./manual/");
  await expect(page.getByRole("heading", { level: 1, name: "FreeDAW user manual" })).toBeVisible();
  await visitAllPages(page, "Getting started");

  // Local search finds the Tune page.
  await page.getByRole("button", { name: "Search" }).first().click();
  await page.getByRole("searchbox").fill("auto-correct");
  await expect(page.locator(".VPLocalSearchBox").getByText("Tune").first()).toBeVisible();
  await page.keyboard.press("Escape");

  // The language switch leads to the same page in Portuguese.
  await page.locator(".VPNavBar .VPNavBarTranslations").hover();
  await page.getByRole("link", { name: "Português (Brasil)" }).click();
  await expect(page).toHaveURL(/\/manual\/pt-br\/glossary\.html$/);
  await expect(page.locator(".vp-doc h1")).toHaveText("Glossário");
  await expect(page.locator("html")).toHaveAttribute("lang", "pt-BR");

  await page.goto("./manual/pt-br/");
  await expect(page.getByRole("heading", { level: 1, name: "Manual do usuário do FreeDAW" })).toBeVisible();
  await visitAllPages(page, "Primeiros passos");
  await page.getByRole("button", { name: "Pesquisar" }).first().click();
  await page.getByRole("searchbox").fill("correção automática");
  await expect(page.locator(".VPLocalSearchBox").getByText("Tune").first()).toBeVisible();

  expect(failed).toEqual([]);
});
