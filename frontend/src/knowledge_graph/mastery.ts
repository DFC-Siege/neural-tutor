export type MasteryLevel = 'unfamiliar' | 'learning' | 'familiar' | 'proficient' | 'mastered'

export type Mastery = { level: MasteryLevel; next_review_at: string }

export const masteryDescriptions: Record<MasteryLevel, string> = {
  unfamiliar: 'Unfamiliar',
  learning: 'Learning',
  familiar: 'Familiar',
  proficient: 'Proficient',
  mastered: 'Mastered',
}
