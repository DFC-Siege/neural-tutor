import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

export default defineConfig({
  root: 'administration',
  cacheDir: '../node_modules/.vite-administration',
  plugins: [vue(), tailwindcss()],
  build: { outDir: '../dist-administration', emptyOutDir: true },
  server: {
    port: 5174,
    strictPort: true,
    proxy: { '/api': 'http://127.0.0.1:3001' },
  },
})
