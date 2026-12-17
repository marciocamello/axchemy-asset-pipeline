import path from "node:path";
import process from "node:process";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      "@": path.resolve(import.meta.dirname, "./src"),
    },
  },

  // App desktop: o bundle é carregado do disco, um chunk grande não pesa
  build: {
    chunkSizeWarningLimit: 1024,
  },

  // Opções para o Tauri (`tauri dev` / `tauri build`)
  // 1. não esconder erros do Rust
  clearScreen: false,
  // 2. o Tauri espera uma porta fixa
  server: {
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
      // 3. não observar o src-tauri
      ignored: ["**/src-tauri/**"],
    },
  },
}));
