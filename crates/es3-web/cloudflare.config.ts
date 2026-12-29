import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "es3",
    compatibilityDate: "2026-12-29",
    workersDev: false,
    previewUrls: true,
    observability: { enabled: true },
    domains: ["es3.skm.tools"],
  },
});
