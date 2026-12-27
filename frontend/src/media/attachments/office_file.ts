import { strFromU8, unzipSync, type Unzipped } from 'fflate'
import { translate } from '../../localization/translate'
import { ReadableError } from '../../server/request'
import { readOpenDocument } from './open_document'
import { readSharedStrings, readSheet } from './spreadsheet'
import { readXml } from './xml_tokens'

const maximumPartBytes = 100_000_000
const readableParts =
  /^(word\/(document\d*|footnotes|endnotes)|ppt\/slides\/slide\d+|xl\/sharedStrings|xl\/worksheets\/sheet\d+|content)\.xml$/

export function isOfficeFile(name: string) {
  return /\.(docx|docm|pptx|pptm|xlsx|xlsm|odt|odp|ods)$/i.test(name)
}

export function readOfficeText(bytes: Uint8Array): string {
  const parts = unpack(bytes)
  const names = Object.keys(parts).sort((first, second) =>
    first.localeCompare(second, 'en', { numeric: true }),
  )
  const sharedStrings = readSharedStrings(readPart(parts, 'xl/sharedStrings.xml'))
  return names
    .filter((name) => name !== 'xl/sharedStrings.xml')
    .map((name) => {
      const xml = readPart(parts, name)
      if (name.startsWith('xl/')) {
        return readSheet(xml, sharedStrings)
      }
      return name === 'content.xml' ? readOpenDocument(xml) : readParagraphs(xml)
    })
    .join('\n\n')
}

function unpack(bytes: Uint8Array): Unzipped {
  try {
    return unzipSync(bytes, {
      filter: ({ name, originalSize }) =>
        readableParts.test(name) && originalSize <= maximumPartBytes,
    })
  } catch {
    throw new ReadableError(translate('This kind of file cannot be read'))
  }
}

function readPart(parts: Unzipped, name: string) {
  return strFromU8(parts[name] ?? new Uint8Array())
}

function readParagraphs(xml: string): string {
  const pieces: string[] = []
  let isText = false
  readXml(xml, ['tabs', 'tabLst', 'Fallback'], {
    open: (name) => {
      isText = name === 't'
      if (name === 'tab') {
        pieces.push('\t')
      } else if (name === 'br' || name === 'cr') {
        pieces.push('\n')
      }
    },
    text: (text) => {
      if (isText) {
        pieces.push(text)
      }
    },
    close: (name) => {
      isText = false
      if (name === 'p') {
        pieces.push('\n')
      }
    },
  })
  return pieces.join('')
}
