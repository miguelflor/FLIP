/// <reference types="vitest/config" />
import { fileURLToPath } from 'node:url'
import { defineConfig, searchForWorkspaceRoot } from 'vite'
import vue from '@vitejs/plugin-vue'
import tailwindcss from '@tailwindcss/vite'

// https://vite.dev/config/
export default defineConfig(({ mode }) => ({
  plugins: [vue(), tailwindcss()],
  // Tauri expects a fixed port
  server: {
    port: 1420,
    strictPort: true,
    // Tests import ../src-tauri/src/errors.rs?raw to check the error codes match the
    // backend, and Vite only serves ?raw files from inside fs.allow. Widen it for
    // Vitest only, so the dev server never serves the Rust sources.
    ...(mode === 'test' && {
      fs: {
        allow: [
          searchForWorkspaceRoot(process.cwd()),
          fileURLToPath(new URL('../src-tauri/src', import.meta.url)),
        ],
      },
    }),
  },
  // Produce assets relative to the index.html
  base: './',
  build: {
    outDir: 'dist',
  },
  test: {
    environment: 'happy-dom',
    setupFiles: ['./src/test-setup.ts'],
  },
}))
