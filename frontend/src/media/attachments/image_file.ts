import { translate } from '../../localization/translate'
import { ReadableError } from '../../server/request'

const longestEdgeInPixels = 2_000
const imageQuality = 0.88

export function readAsBase64(file: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => resolve(removeDataUrlStart(String(reader.result)))
    reader.onerror = () => reject(new ReadableError(translate('This image cannot be opened')))
    reader.readAsDataURL(file)
  })
}

export function removeDataUrlStart(dataUrl: string) {
  return dataUrl.slice(dataUrl.indexOf(',') + 1)
}

export async function shrinkImage(file: Blob): Promise<string> {
  const bitmap = await createImageBitmap(file).catch(() => {
    throw new ReadableError(translate('This image cannot be opened'))
  })
  const scale = Math.min(1, longestEdgeInPixels / Math.max(bitmap.width, bitmap.height))
  const { canvas, context } = createWhiteCanvas(bitmap.width * scale, bitmap.height * scale)
  context.drawImage(bitmap, 0, 0, canvas.width, canvas.height)
  bitmap.close()
  return encodeCanvas(canvas)
}

export function createWhiteCanvas(width: number, height: number) {
  const canvas = document.createElement('canvas')
  canvas.width = Math.max(1, Math.round(width))
  canvas.height = Math.max(1, Math.round(height))
  const context = canvas.getContext('2d')
  if (context === null) {
    throw new ReadableError(translate('This image cannot be opened'))
  }
  context.fillStyle = 'white'
  context.fillRect(0, 0, canvas.width, canvas.height)
  return { canvas, context }
}

export function encodeCanvas(canvas: HTMLCanvasElement) {
  return canvas.toDataURL('image/jpeg', imageQuality)
}
