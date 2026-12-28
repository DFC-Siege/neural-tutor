import { ref } from 'vue'
import { describeError, sendRequest, sendWhileLeaving } from '../server/request'
import { appearance, completeAppearance, defaultAppearance, type Appearance } from './appearance'

const pauseBeforeSavingInMilliseconds = 500

export const savingProblem = ref<string>()

let unsavedAppearance: Appearance | undefined
let savingTimer: number | undefined
let lastSave = Promise.resolve()

export function showAccountAppearance(accountAppearance: Appearance | null) {
  if (accountAppearance !== null) {
    appearance.value = completeAppearance(accountAppearance)
  } else if (JSON.stringify(appearance.value) !== JSON.stringify(defaultAppearance)) {
    scheduleSaving()
  }
}

export function scheduleSaving() {
  unsavedAppearance = appearance.value
  window.clearTimeout(savingTimer)
  savingTimer = window.setTimeout(() => {
    lastSave = lastSave.then(saveAppearance)
  }, pauseBeforeSavingInMilliseconds)
}

export function saveAppearanceBeforeLeaving() {
  if (unsavedAppearance !== undefined) {
    sendWhileLeaving('PUT', '/account/appearance', unsavedAppearance)
  }
}

async function saveAppearance() {
  const savedAppearance = JSON.stringify(appearance.value)
  try {
    await sendRequest<void>('PUT', '/account/appearance', appearance.value)
    savingProblem.value = undefined
    if (JSON.stringify(appearance.value) === savedAppearance) {
      unsavedAppearance = undefined
    }
  } catch (error) {
    savingProblem.value = describeError(error)
  }
}
