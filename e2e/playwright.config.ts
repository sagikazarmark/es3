import { defineConfig, devices } from "@playwright/test";

const browser = process.env.E2E_BROWSER ?? "chromium";
if (browser !== "chromium" && browser !== "firefox" && browser !== "webkit") {
  throw new Error(`Unknown E2E_BROWSER: ${browser}`);
}
const device = { chromium: "Desktop Chrome", firefox: "Desktop Firefox", webkit: "Desktop Safari" }[browser];
const egl = process.env.WEBKIT_EGL_VENDOR;
if (browser === "webkit" && egl) {
  process.env.__EGL_VENDOR_LIBRARY_FILENAMES = egl;
  process.env.LIBGL_ALWAYS_SOFTWARE = "1";
}

const production = process.env.DEMO_PRODUCTION === "1";
const baseURL = production ? "http://127.0.0.1:18192" : process.env.PLAYWRIGHT_BASE_URL;

export default defineConfig({
  forbidOnly: !!process.env.CI,
  webServer: production ? {
    command: "caddy file-server --root ../crates/es3-web/dist/public --listen 127.0.0.1:18192",
    url: baseURL,
  } : undefined,
  outputDir: "build/playwright/test-results",
  use: {
    ...devices[device],
    browserName: browser,
    baseURL,
    channel: browser === "chromium" ? "chromium" : undefined,
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
  },
});
