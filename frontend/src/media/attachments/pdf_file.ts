import {
  GlobalWorkerOptions,
  OPS,
  PasswordException,
  getDocument,
  type PDFDocumentProxy,
  type PDFPageProxy,
} from 'pdfjs-dist/legacy/build/pdf.mjs'
import workerAddress from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url'
import { translate } from '../../localization/translate'
import { ReadableError } from '../../server/request'
import { createWhiteCanvas, encodeCanvas } from './image_file'

const minimumCharactersPerPage = 20
const glyphVariants = /[\u2e80-\u2fdf\ufb00-\ufb06]/g
const imageOperations: number[] = [
  OPS.paintImageXObject,
  OPS.paintInlineImageXObject,
  OPS.paintImageMaskXObject,
]
const pageEdgeInPixels = 1_800
const supportAddress = import.meta.env.DEV ? '/node_modules/pdfjs-dist' : '/pdf'

GlobalWorkerOptions.workerSrc = workerAddress

type PdfContent = { text: string; scans: string[]; scannedPageCount: number }
type PdfPage = { number: number; text: string; isScan: boolean }

export async function readPdf(bytes: Uint8Array, maximumScans: number): Promise<PdfContent> {
  const loading = getDocument({
    data: bytes,
    cMapUrl: `${supportAddress}/cmaps/`,
    wasmUrl: `${supportAddress}/wasm/`,
  })
  try {
    const document = await loading.promise
    const pages = await readPages(document)
    const scannedNumbers = pages.filter(({ isScan }) => isScan).map(({ number }) => number)
    const scans = await drawPages(document, scannedNumbers.slice(0, maximumScans))
    const hasText = pages.some(({ text }) => text.trim() !== '')
    return {
      text: hasText ? pages.map(describePage).join('\n\n') : '',
      scans,
      scannedPageCount: scannedNumbers.length,
    }
  } catch (error) {
    if (error instanceof PasswordException) {
      throw new ReadableError(translate('This PDF is locked with a password'))
    }
    throw new ReadableError(translate('This PDF cannot be opened'))
  } finally {
    await loading.destroy()
  }
}

async function readPages(document: PDFDocumentProxy): Promise<PdfPage[]> {
  const pages: PdfPage[] = []
  for (let number = 1; number <= document.numPages; number += 1) {
    const page = await document.getPage(number)
    const { items } = await page.getTextContent()
    const pieces = items.map((item) =>
      'str' in item ? `${item.str}${item.hasEOL ? '\n' : ''}` : '',
    )
    const text = replaceGlyphVariants(pieces.join(''))
    const hasLittleText = text.replace(/\s/g, '').length < minimumCharactersPerPage
    pages.push({ number, text, isScan: hasLittleText && (await showsImage(page)) })
    page.cleanup()
  }
  return pages
}

async function showsImage(page: PDFPageProxy): Promise<boolean> {
  const { fnArray } = await page.getOperatorList()
  return fnArray.some((operation) => imageOperations.includes(operation))
}

function describePage({ number, text, isScan }: PdfPage): string {
  return `Page ${number}\n${isScan ? '(scanned page)' : text}`
}

function replaceGlyphVariants(text: string) {
  return text.replace(glyphVariants, (character) => character.normalize('NFKC'))
}

async function drawPages(document: PDFDocumentProxy, numbers: number[]): Promise<string[]> {
  const images: string[] = []
  for (const number of numbers) {
    const page = await document.getPage(number)
    const { width, height } = page.getViewport({ scale: 1 })
    const viewport = page.getViewport({ scale: pageEdgeInPixels / Math.max(width, height) })
    const { canvas } = createWhiteCanvas(viewport.width, viewport.height)
    await page.render({ canvas, viewport }).promise
    images.push(encodeCanvas(canvas))
  }
  return images
}
