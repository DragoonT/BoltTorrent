import { defineConfig } from "vite";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";

// Built into dist/ and embedded into the Tauri app (crates/bolttorrent_app).
export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  server: {
    port: 3031,
    strictPort: true,
  },
  build: {
    target: "chrome120",
    chunkSizeWarningLimit: 1500,
  },
});
