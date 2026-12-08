import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig({
  plugins: [vue()],
  build: {
    target: 'esnext',
    minify: 'terser',
    outDir: '../dist',
  },
  server: {
    port: 5173,
  },
})
