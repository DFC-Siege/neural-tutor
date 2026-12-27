import { translate } from '../../localization/translate'
import { ReadableError } from '../../server/request'

export function decodeText(bytes: Uint8Array): string {
  const encoding = findMarkedEncoding(bytes)
  if (encoding !== undefined) {
    return new TextDecoder(encoding).decode(bytes)
  }
  if (bytes.includes(0)) {
    throw new ReadableError(translate('This kind of file cannot be read'))
  }
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes)
  } catch {
    return new TextDecoder('windows-1252').decode(bytes)
  }
}

function findMarkedEncoding([first, second]: Uint8Array) {
  if (first === 0xff && second === 0xfe) {
    return 'utf-16le'
  }
  return first === 0xfe && second === 0xff ? 'utf-16be' : undefined
}
