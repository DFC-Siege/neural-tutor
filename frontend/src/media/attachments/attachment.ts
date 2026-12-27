import { translate } from '../../localization/translate'
import { ReadableError } from '../../server/request'
import { removeDataUrlStart, shrinkImage } from './image_file'
import { isOfficeFile, readOfficeText } from './office_file'
import { decodeText } from './text_file'

const maximumImages = 4
const maximumFiles = 4
const maximumFileBytes = 50_000_000
const maximumTextCharacters = 2_000_000

export type AttachmentContent = { kind: 'image'; dataUrl: string } | { kind: 'file'; text: string }

export type QuestionAttachment = { id: string; name: string; content: AttachmentContent }

export type AttachmentSelection = { attachments: QuestionAttachment[]; problem: string }

type FileContents = { contents: AttachmentContent[]; problem: string }

let attachmentCount = 0

export async function readAttachments(file: File): Promise<AttachmentSelection> {
  const { contents, problem } = await readContents(file)
  const attachments = contents.map((content) => {
    attachmentCount += 1
    return { id: String(attachmentCount), name: file.name, content }
  })
  return { attachments, problem }
}

export function limitAttachments(attachments: QuestionAttachment[]): AttachmentSelection {
  const images = attachments.filter(({ content }) => content.kind === 'image')
  const files = attachments.filter(({ content }) => content.kind === 'file')
  const kept = new Set([...images.slice(0, maximumImages), ...files.slice(0, maximumFiles)])
  let problem = ''
  if (images.length > maximumImages) {
    problem = translate('Add at most 4 images')
  } else if (files.length > maximumFiles) {
    problem = translate('Add at most 4 files')
  }
  return { attachments: attachments.filter((attachment) => kept.has(attachment)), problem }
}

export function encodeAttachments(attachments: QuestionAttachment[]) {
  const images: string[] = []
  const files: { name: string; text: string }[] = []
  for (const { name, content } of attachments) {
    if (content.kind === 'image') {
      images.push(removeDataUrlStart(content.dataUrl))
    } else {
      files.push({ name, text: content.text })
    }
  }
  return { images, files }
}

async function readContents(file: File): Promise<FileContents> {
  if (file.type.startsWith('image/') && file.type !== 'image/svg+xml') {
    return { contents: [{ kind: 'image', dataUrl: await shrinkImage(file) }], problem: '' }
  }
  if (file.size > maximumFileBytes) {
    throw new ReadableError(translate('This file is too large'))
  }
  const bytes = new Uint8Array(await file.arrayBuffer())
  if (startsWithPdfMarker(bytes)) {
    return readPdfContents(bytes)
  }
  const text = isOfficeFile(file.name) ? readOfficeText(bytes) : decodeText(bytes)
  return { contents: [createFileContent(text)], problem: '' }
}

async function readPdfContents(bytes: Uint8Array): Promise<FileContents> {
  const { readPdf } = await import('./pdf_file')
  const { text, scans, scannedPageCount } = await readPdf(bytes, maximumImages)
  const images = scans.map((dataUrl): AttachmentContent => ({ kind: 'image', dataUrl }))
  const contents = text === '' && images.length > 0 ? images : [createFileContent(text), ...images]
  const problem =
    scannedPageCount > scans.length
      ? translate('Only the first 4 of {count} scanned pages are included', {
          count: scannedPageCount,
        })
      : ''
  return { contents, problem }
}

function startsWithPdfMarker(bytes: Uint8Array) {
  return new TextDecoder('latin1').decode(bytes.subarray(0, 1_024)).includes('%PDF-')
}

function createFileContent(text: string): AttachmentContent {
  if (text.trim() === '') {
    throw new ReadableError(translate('There is no readable text in this file'))
  }
  if (text.length > maximumTextCharacters) {
    throw new ReadableError(translate('There is too much text in this file'))
  }
  return { kind: 'file', text }
}
