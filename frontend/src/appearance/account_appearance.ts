import { createDelayedSaving } from '../server/delayed_saving'
import { appearance, completeAppearance, defaultAppearance, type Appearance } from './appearance'

export const appearanceSaving = createDelayedSaving('/account/appearance', () => appearance.value)

export function showAccountAppearance(accountAppearance: Appearance | null) {
  if (accountAppearance !== null) {
    appearance.value = completeAppearance(accountAppearance)
  } else if (JSON.stringify(appearance.value) !== JSON.stringify(defaultAppearance)) {
    appearanceSaving.schedule()
  }
}
