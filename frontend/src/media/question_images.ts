import { translate } from '../localization/translate'
import { ReadableError } from '../server/request'

export const MAXIMUM_IMAGES = 4
const longestEdgeInPixels = 2_000
const imageQuality = 0.88

export type QuestionImage = { id: string; name: string; dataUrl: string }

export async function readQuestionImage(file: Blob, name: string): Promise<QuestionImage> {
  return { id: crypto.randomUUID(), name, dataUrl: await shrinkImage(file) }
}

export function encodeImages(images: QuestionImage[]): string[] {
  return images.map(({ dataUrl }) => dataUrl.slice(dataUrl.indexOf(',') + 1))
}

export function findImageFiles(files: Iterable<File> | undefined): File[] {
  return [...(files ?? [])].filter(({ type }) => type.startsWith('image/'))
}

async function shrinkImage(file: Blob): Promise<string> {
  const bitmap = await createImageBitmap(file).catch(() => {
    throw new ReadableError(translate('This image cannot be opened'))
  })
  const scale = Math.min(1, longestEdgeInPixels / Math.max(bitmap.width, bitmap.height))
  const canvas = document.createElement('canvas')
  canvas.width = Math.max(1, Math.round(bitmap.width * scale))
  canvas.height = Math.max(1, Math.round(bitmap.height * scale))
  const context = canvas.getContext('2d')
  if (context === null) {
    throw new ReadableError(translate('This image cannot be opened'))
  }
  context.fillStyle = 'white'
  context.fillRect(0, 0, canvas.width, canvas.height)
  context.drawImage(bitmap, 0, 0, canvas.width, canvas.height)
  bitmap.close()
  return canvas.toDataURL('image/jpeg', imageQuality)
}
