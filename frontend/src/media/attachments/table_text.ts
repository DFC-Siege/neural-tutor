const maximumRepeatedCells = 50

export class TableText {
  private readonly rows: string[] = []
  private cells: string[] = []

  get cellCount() {
    return this.cells.length
  }

  addCell(text: string, count = 1) {
    const tidyText = text.trim().replace(/\s+/g, ' ')
    for (let index = 0; index < Math.min(count, maximumRepeatedCells); index += 1) {
      this.cells.push(tidyText)
    }
  }

  endRow() {
    this.rows.push(this.cells.join('\t').trimEnd())
    this.cells = []
  }

  toString() {
    return this.rows.filter((row) => row !== '').join('\n')
  }
}
