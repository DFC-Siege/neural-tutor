import type { PracticeCard, Recall } from './practice_card'
import { shuffle } from './shuffle'

export const cardsPerStep = 5

export type PracticeRound = {
  kind: 'due' | 'extra'
  currentStep: string[]
  laterSteps: string[][]
  forgottenCards: string[]
}

export function startRound(kind: PracticeRound['kind'], cards: PracticeCard[]): PracticeRound {
  const cardIds = cards.map(({ id }) => id)
  const steps: string[][] = []
  for (let start = 0; start < cardIds.length; start += cardsPerStep) {
    steps.push(shuffle(cardIds.slice(start, start + cardsPerStep)))
  }
  const [currentStep = [], ...laterSteps] = steps
  return { kind, currentStep, laterSteps, forgottenCards: [] }
}

export function listRemainingCards({ currentStep, laterSteps }: PracticeRound): string[] {
  return [...currentStep, ...laterSteps.flat()]
}

export function continueRound(round: PracticeRound, cardId: string, recall: Recall): PracticeRound {
  const withoutCard = (step: string[]) => step.filter((id) => id !== cardId)
  const currentStep = withoutCard(round.currentStep)
  const laterSteps = round.laterSteps.map(withoutCard)
  if (recall === 'forgotten') {
    const forgottenCards = [...round.forgottenCards, cardId]
    return { ...round, currentStep: [...currentStep, cardId], laterSteps, forgottenCards }
  }
  if (currentStep.length > 0) {
    return { ...round, currentStep, laterSteps }
  }
  const [nextStep = [], ...stepsAfterNext] = laterSteps
  return { ...round, currentStep: nextStep, laterSteps: stepsAfterNext }
}

export function orderDueCards(cards: PracticeCard[]): PracticeCard[] {
  const newCards = cards.filter(({ level }) => level === 'unfamiliar')
  const categories = [...new Set(newCards.map(({ category }) => category))]
  return [
    ...cards.filter(({ level }) => level !== 'unfamiliar'),
    ...categories.flatMap((name) => newCards.filter(({ category }) => category === name)),
  ]
}
