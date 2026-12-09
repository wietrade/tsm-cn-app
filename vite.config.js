import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig({
  plugins: [vue()],
  build: {
    target: 'esnext',
    minify: 'esbuild',
    outDir: 'dist',
  },
  server: {
    port: 5173,
    watch: {
      ignored: ['**/src-tauri/**', '**/release/**'],
    },
  },
})
