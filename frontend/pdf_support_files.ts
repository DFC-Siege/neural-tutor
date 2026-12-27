import { readFileSync, readdirSync } from 'node:fs'
import type { Plugin } from 'vite'

const packageDirectory = new URL('./node_modules/pdfjs-dist/', import.meta.url)

export function addPdfSupportFiles(): Plugin {
  return {
    name: 'pdf-support-files',
    apply: 'build',
    generateBundle() {
      for (const directory of ['cmaps', 'wasm']) {
        for (const name of readdirSync(new URL(`${directory}/`, packageDirectory))) {
          this.emitFile({
            type: 'asset',
            fileName: `pdf/${directory}/${name}`,
            source: readFileSync(new URL(`${directory}/${name}`, packageDirectory)),
          })
        }
      }
    },
  }
}
