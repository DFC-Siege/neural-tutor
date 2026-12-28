import type { PracticeCard } from './practice_card'

export function isTypedAnswerCorrect({ back }: PracticeCard, typedAnswer: string): boolean {
  const withoutRemarks = back.replace(/\([^)]*\)/g, '')
  const accepted = [back, withoutRemarks, ...withoutRemarks.split(/[/,;]|\bor\b/)].map(normalize)
  const answer = normalize(typedAnswer)
  return answer !== '' && accepted.includes(answer)
}

function normalize(text: string): string {
  return text
    .normalize('NFKD')
    .replace(/[\u0300-\u036f]/g, '')
    .normalize('NFC')
    .toLowerCase()
    .replace(/[.!?*$"'’“”]/g, '')
    .trim()
    .replace(/^(the|an?|to)\s+/, '')
    .replace(/\s+/g, ' ')
}
