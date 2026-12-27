import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'
import { addPdfSupportFiles } from './pdf_support_files.ts'

export default defineConfig({
  plugins: [vue(), tailwindcss(), addPdfSupportFiles()],
  server: {
    proxy: { '/api': 'http://127.0.0.1:3000' },
  },
})
