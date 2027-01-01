import path from 'node:path'
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import tailwindcss from '@tailwindcss/vite'

// @ts-expect-error `process` comes from Node.js, whose types are not installed
const host = process.env.TAURI_DEV_HOST;

export default defineConfig(async () => ({
  plugins: [vue(), tailwindcss()],

  resolve: {
    alias: {
      '@/': `${path.resolve(__dirname, 'src')}/`,
    },
  },

  // Keeps the Rust errors visible in the terminal.
  clearScreen: false,

  server: {
    // Tauri always looks for the interface on this port (see `tauri.conf.json`).
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // The Rust files are watched by Tauri.
      ignored: ["**/src-tauri/**"],
    },
  },
}));
