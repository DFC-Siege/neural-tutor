export type CodeLine = { change: 'same' | 'added' | 'removed'; text: string }

const maximumComparisons = 4_000_000

export function compareCode(previousCode: string, code: string): CodeLine[] {
  const previousLines = previousCode.split('\n')
  const lines = code.split('\n')
  const startCount = countEqualStart(previousLines, lines)
  const endCount = countEqualStart(
    previousLines.slice(startCount).reverse(),
    lines.slice(startCount).reverse(),
  )
  return [
    ...lines.slice(0, startCount).map(markAs('same')),
    ...compareLines(
      previousLines.slice(startCount, previousLines.length - endCount),
      lines.slice(startCount, lines.length - endCount),
    ),
    ...lines.slice(lines.length - endCount).map(markAs('same')),
  ]
}

function markAs(change: CodeLine['change']) {
  return (text: string): CodeLine => ({ change, text })
}

function countEqualStart(previousLines: string[], lines: string[]): number {
  const firstDifference = lines.findIndex((line, index) => line !== previousLines[index])
  return firstDifference === -1 ? lines.length : firstDifference
}

function compareLines(previousLines: string[], lines: string[]): CodeLine[] {
  if (previousLines.length * lines.length > maximumComparisons) {
    return [...previousLines.map(markAs('removed')), ...lines.map(markAs('added'))]
  }
  const commonCounts = countCommonLines(previousLines, lines)
  const result: CodeLine[] = []
  let previousIndex = 0
  let index = 0
  while (previousIndex < previousLines.length || index < lines.length) {
    const previousLine = previousLines[previousIndex]
    const line = lines[index]
    if (previousLine !== undefined && previousLine === line) {
      result.push({ change: 'same', text: line })
      previousIndex++
      index++
    } else if (
      previousLine !== undefined &&
      (line === undefined ||
        readCount(commonCounts, previousIndex + 1, index) >=
          readCount(commonCounts, previousIndex, index + 1))
    ) {
      result.push({ change: 'removed', text: previousLine })
      previousIndex++
    } else {
      result.push({ change: 'added', text: line ?? '' })
      index++
    }
  }
  return result
}

function countCommonLines(previousLines: string[], lines: string[]): number[][] {
  const counts = previousLines.map(() => new Array<number>(lines.length).fill(0))
  for (let previousIndex = previousLines.length - 1; previousIndex >= 0; previousIndex--) {
    for (let index = lines.length - 1; index >= 0; index--) {
      counts[previousIndex]![index] =
        previousLines[previousIndex] === lines[index]
          ? readCount(counts, previousIndex + 1, index + 1) + 1
          : Math.max(
              readCount(counts, previousIndex + 1, index),
              readCount(counts, previousIndex, index + 1),
            )
    }
  }
  return counts
}

function readCount(counts: number[][], previousIndex: number, index: number): number {
  return counts[previousIndex]?.[index] ?? 0
}
