import type { PracticeCard, Recall } from './practice_card'
import { shuffle } from './shuffle'

export const cardsPerStep = 5

export type PracticeRound = {
  kind: 'due' | 'extra'
  steps: string[][]
  forgottenCards: string[]
}

export function startRound(kind: PracticeRound['kind'], cards: PracticeCard[]): PracticeRound {
  const cardIds = cards.map(({ id }) => id)
  const steps: string[][] = []
  for (let start = 0; start < cardIds.length; start += cardsPerStep) {
    steps.push(shuffle(cardIds.slice(start, start + cardsPerStep)))
  }
  return { kind, steps, forgottenCards: [] }
}

export function keepCards(round: PracticeRound, cards: PracticeCard[]): PracticeRound {
  const cardIds = new Set(cards.map(({ id }) => id))
  const steps = round.steps
    .map((step) => step.filter((id) => cardIds.has(id)))
    .filter((step) => step.length > 0)
  return { ...round, steps }
}

export function continueRound(round: PracticeRound, cardId: string, recall: Recall): PracticeRound {
  const [currentStep = [], ...laterSteps] = round.steps
  const otherCards = currentStep.filter((id) => id !== cardId)
  if (recall === 'forgotten') {
    const forgottenCards = [...round.forgottenCards, cardId]
    return { ...round, steps: [[...otherCards, cardId], ...laterSteps], forgottenCards }
  }
  return { ...round, steps: otherCards.length > 0 ? [otherCards, ...laterSteps] : laterSteps }
}

export function orderDueCards(cards: PracticeCard[]): PracticeCard[] {
  const newCards = cards.filter(({ level }) => level === 'unfamiliar')
  const categories = [...new Set(newCards.map(({ category }) => category))]
  return [
    ...cards.filter(({ level }) => level !== 'unfamiliar'),
    ...categories.flatMap((name) => newCards.filter(({ category }) => category === name)),
  ]
}
