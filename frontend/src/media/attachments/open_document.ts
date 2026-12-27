import { TableText } from './table_text'
import { readAttribute, readXml } from './xml_tokens'

export function readOpenDocument(xml: string): string {
  const body = xml.slice(Math.max(0, xml.indexOf('<office:body')))
  const pieces: string[] = []
  let table = new TableText()
  let tableDepth = 0
  let cell = ''
  let repeatCount = 1

  function add(text: string) {
    if (tableDepth > 0) {
      cell += text
    } else {
      pieces.push(text)
    }
  }

  readXml(body, ['tracked-changes', 'annotation'], {
    open: (name, attributes) => {
      if (name === 'table') {
        tableDepth += 1
      } else if (name === 'table-cell' || name === 'covered-table-cell') {
        cell = ''
        repeatCount = Number(readAttribute(attributes, 'number-columns-repeated') ?? 1)
      } else if (name === 's' || name === 'tab') {
        add(' ')
      } else if (name === 'line-break') {
        add('\n')
      }
    },
    text: add,
    close: (name) => {
      if (name === 'p' || name === 'h') {
        add('\n')
      } else if (name === 'table-cell' || name === 'covered-table-cell') {
        table.addCell(cell, repeatCount)
        cell = ''
      } else if (name === 'table-row') {
        table.endRow()
      } else if (name === 'table') {
        tableDepth -= 1
        if (tableDepth === 0) {
          pieces.push(`${table}\n`)
          table = new TableText()
        }
      }
    },
  })
  return pieces.join('')
}
