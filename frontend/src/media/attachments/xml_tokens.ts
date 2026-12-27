const tokens = /<(\/?)(?:[\w.-]+:)?([\w.-]+)((?:[^>"']|"[^"]*"|'[^']*')*)>|([^<]+)/g
const namedCharacters: Record<string, string> = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'" }

export type XmlHandler = {
  open?: (name: string, attributes: string) => void
  close?: (name: string) => void
  text?: (text: string) => void
}

export function readXml(xml: string, ignoredElements: string[], handler: XmlHandler) {
  let ignoredDepth = 0
  for (const [, slash, name, attributes = '', text] of xml.matchAll(tokens)) {
    if (name === undefined) {
      if (ignoredDepth === 0 && text !== undefined) {
        handler.text?.(decodeCharacters(text))
      }
      continue
    }
    const isClosing = slash === '/'
    const isEmpty = attributes.endsWith('/')
    if (ignoredElements.includes(name)) {
      if (!isEmpty) {
        ignoredDepth += isClosing ? -1 : 1
      }
      continue
    }
    if (ignoredDepth > 0) {
      continue
    }
    if (!isClosing) {
      handler.open?.(name, attributes)
    }
    if (isClosing || isEmpty) {
      handler.close?.(name)
    }
  }
}

export function readAttribute(attributes: string, name: string): string | undefined {
  return new RegExp(`(?:^|[\\s:])${name}="([^"]*)"`).exec(attributes)?.[1]
}

function decodeCharacters(text: string): string {
  return text.replace(
    /&(?:#x([\da-f]+)|#(\d+)|(\w+));/gi,
    (original, hexadecimal, decimal, name) => {
      if (name !== undefined) {
        return namedCharacters[name] ?? original
      }
      const code = hexadecimal === undefined ? Number(decimal) : parseInt(hexadecimal, 16)
      return code <= 0x10ffff ? String.fromCodePoint(code) : original
    },
  )
}
