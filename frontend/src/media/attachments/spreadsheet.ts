import { TableText } from './table_text'
import { readAttribute, readXml } from './xml_tokens'

export function readSharedStrings(xml: string): string[] {
  const strings: string[] = []
  let string = ''
  let isText = false
  readXml(xml, ['rPh'], {
    open: (name) => (isText = name === 't'),
    text: (text) => (string += isText ? text : ''),
    close: (name) => {
      isText = false
      if (name === 'si') {
        strings.push(string)
        string = ''
      }
    },
  })
  return strings
}

export function readSheet(xml: string, sharedStrings: string[]): string {
  const table = new TableText()
  let value = ''
  let isValue = false
  let isShared = false
  readXml(xml, ['f', 'rPh'], {
    open: (name, attributes) => {
      isValue = name === 'v' || name === 't'
      if (name === 'c') {
        isShared = readAttribute(attributes, 't') === 's'
        value = ''
        const column = findColumn(readAttribute(attributes, 'r'))
        table.addCell('', Math.max(0, column - table.cellCount))
      }
    },
    text: (text) => (value += isValue ? text : ''),
    close: (name) => {
      isValue = false
      if (name === 'c') {
        table.addCell(isShared ? (sharedStrings[Number(value)] ?? '') : value)
      } else if (name === 'row') {
        table.endRow()
      }
    },
  })
  return table.toString()
}

function findColumn(cellAddress = ''): number {
  const letters = /^[A-Z]+/.exec(cellAddress)?.[0] ?? 'A'
  return [...letters].reduce((column, letter) => column * 26 + letter.charCodeAt(0) - 64, 0) - 1
}
