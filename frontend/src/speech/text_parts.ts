const MAXIMUM_PART_CHARACTERS = 400

export function splitText(text: string): string[] {
  const sentences = text.match(/[^.!?。！？\n]+[.!?。！？\n]*/gu) ?? []
  const parts: string[] = []
  for (const sentence of sentences.flatMap(cutLongSentence)) {
    const previousPart = parts.at(-1)
    if (
      previousPart !== undefined &&
      previousPart.length + sentence.length <= MAXIMUM_PART_CHARACTERS
    ) {
      parts[parts.length - 1] = previousPart + sentence
    } else {
      parts.push(sentence)
    }
  }
  return parts.map((part) => part.trim()).filter((part) => part !== '')
}

function cutLongSentence(sentence: string): string[] {
  return (
    sentence.match(
      new RegExp(`.{1,${MAXIMUM_PART_CHARACTERS}}(?!\\S)|.{1,${MAXIMUM_PART_CHARACTERS}}`, 'gsu'),
    ) ?? []
  )
}
