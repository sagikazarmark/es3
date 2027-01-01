export default async function language(page) {
  await page.locator('main[lang="hu-HU"]').waitFor({ state: "attached" });
  await page.locator('[aria-controls="language-menu"]').evaluate((button) => button.click());
  await page.locator("#language-menu button").last().evaluate((button) => button.click());
  await page.locator('main[lang="en-US"]').waitFor({ state: "attached", timeout: 5000 });
  console.log("Lightpanda: switched language");
}
