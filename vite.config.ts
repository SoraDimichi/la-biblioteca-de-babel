import { defineConfig } from "vite";

export default defineConfig({
  build: {
    target: "ES2022",
  },
  worker: {
    format: "es",
  },
  preview: {
    host: "0.0.0.0",
    port: 4173,
    allowedHosts: true,
  },
});
