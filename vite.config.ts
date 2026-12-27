import { defineConfig } from "vite";

export default defineConfig({
  // the same build works in every folder of a server
  base: "./",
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
