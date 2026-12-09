import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// Tauri expects the dev server on a fixed port with no strict mode; the built
// app is served from dist/ by Tauri (frontendDist). Keep the base relative so
// assets resolve under tauri://localhost and file:// alike.
export default defineConfig({
  plugins: [react()],
  base: './',
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    target: 'es2022',
  },
});