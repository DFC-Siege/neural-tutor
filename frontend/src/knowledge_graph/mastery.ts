import type { TranslationKey } from '../localization/translate'

export type MasteryLevel = 'unfamiliar' | 'learning' | 'familiar' | 'proficient' | 'mastered'

export type Mastery = { level: MasteryLevel; next_review_at: string }

export const masteryDescriptions: Record<MasteryLevel, TranslationKey> = {
  unfamiliar: 'Unfamiliar',
  learning: 'Learning',
  familiar: 'Familiar',
  proficient: 'Proficient',
  mastered: 'Mastered',
}
