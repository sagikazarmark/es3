import { expect, test } from "@playwright/test";

test("the language switch survives a reload", async ({ page }) => {
  const response = await page.goto("/");
  expect(await response?.text()).toContain("<title>es3 Extractor</title>");
  const main = page.locator("main[lang]");
  await expect(main).toHaveAttribute("lang", "hu-HU", { timeout: 60_000 });
  await page.locator('[aria-controls="language-menu"]').click();
  await page.locator("#language-menu button").last().click();
  await expect(main).toHaveAttribute("lang", "en-US");
  await page.reload();
  await expect(main).toHaveAttribute("lang", "en-US");
});
