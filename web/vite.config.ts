import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'
import { viteSingleFile } from 'vite-plugin-singlefile'

export default defineConfig({
  // The app embeds the page, so scripts, styles and the wasm go into one file.
  plugins: [react(), viteSingleFile()],
  build: {
    // build.rs sends the result to Cargo's OUT_DIR.
    outDir: process.env.RUSTOKE_WEB_OUT ?? 'dist',
    emptyOutDir: true,
  },
  server: {
    // `npm run dev` talks to a running app.
    proxy: { '/api': process.env.RUSTOKE_API ?? 'http://127.0.0.1:8787' },
  },
})
