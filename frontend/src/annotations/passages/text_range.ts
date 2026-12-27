export type TextRange = { start_position: number; end_position: number }

export type Passage = TextRange & { quote: string }

export function trimRange(text: string, { start_position, end_position }: TextRange): TextRange {
  const selectedText = text.slice(start_position, end_position)
  return {
    start_position: end_position - selectedText.trimStart().length,
    end_position: start_position + selectedText.trimEnd().length,
  }
}

export function locatePassage(text: string, passage: Passage): TextRange | undefined {
  const { start_position, end_position, quote } = passage
  if (text.slice(start_position, end_position) === quote) {
    return passage
  }
  const start = findOccurrences(text, quote).reduce(
    (nearest, position) =>
      Math.abs(position - start_position) < Math.abs(nearest - start_position) ? position : nearest,
    Infinity,
  )
  return start === Infinity
    ? undefined
    : { start_position: start, end_position: start + quote.length }
}

function findOccurrences(text: string, quote: string): number[] {
  const positions: number[] = []
  let position = text.indexOf(quote)
  while (position !== -1) {
    positions.push(position)
    position = text.indexOf(quote, position + 1)
  }
  return positions
}

export function isOverlapping(first: TextRange, second: TextRange): boolean {
  return first.start_position < second.end_position && first.end_position > second.start_position
}

export function extendOverOverlaps(range: TextRange, existingRanges: TextRange[]): TextRange {
  const overlappingRanges = existingRanges.filter(
    (existingRange) => isOverlapping(existingRange, range),
  )
  return {
    start_position: Math.min(
      range.start_position,
      ...overlappingRanges.map(({ start_position }) => start_position),
    ),
    end_position: Math.max(
      range.end_position,
      ...overlappingRanges.map(({ end_position }) => end_position),
    ),
  }
}
