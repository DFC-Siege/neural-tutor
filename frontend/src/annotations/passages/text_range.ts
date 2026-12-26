export type TextRange = { start_position: number; end_position: number }

export type Passage = TextRange & { quote: string }

export function trimRange(text: string, { start_position, end_position }: TextRange): TextRange {
  const selectedText = text.slice(start_position, end_position)
  return {
    start_position: end_position - selectedText.trimStart().length,
    end_position: start_position + selectedText.trimEnd().length,
  }
}

export function extendOverOverlaps(range: TextRange, existingRanges: TextRange[]): TextRange {
  const overlappingRanges = existingRanges.filter(
    ({ start_position, end_position }) =>
      start_position < range.end_position && end_position > range.start_position,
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
