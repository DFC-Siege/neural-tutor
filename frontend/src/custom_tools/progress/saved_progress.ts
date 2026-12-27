import { shallowReactive } from 'vue'
import { describeError, sendRequest, sendWhileLeaving, ServerError } from '../../server/request'

export type ProgressPlace = `/custom-tools/${string}` | `/custom-tool-uses/${string}`

const pauseBetweenSavesInMilliseconds = 1_000
const pauseAfterFailureInMilliseconds = 10_000

export const savingProblems = shallowReactive(new Map<ProgressPlace, string>())
const progressOfPlaces = shallowReactive(new Map<ProgressPlace, unknown>())
const unsavedPlaces = new Set<ProgressPlace>()
const scheduledPlaces = new Set<ProgressPlace>()

export function readProgress(place: ProgressPlace): unknown {
  return progressOfPlaces.get(place) ?? null
}

export function receiveProgress(place: ProgressPlace, progress: unknown) {
  if (!unsavedPlaces.has(place)) {
    progressOfPlaces.set(place, progress)
  }
}

export function saveProgress(place: ProgressPlace, progress: unknown) {
  progressOfPlaces.set(place, progress)
  unsavedPlaces.add(place)
  scheduleSending(place, pauseBetweenSavesInMilliseconds)
}

export async function startOver(place: ProgressPlace) {
  await sendRequest<void>('DELETE', `${place}/progress`)
  progressOfPlaces.set(place, null)
  unsavedPlaces.delete(place)
  savingProblems.delete(place)
}

export function saveBeforeLeaving() {
  for (const place of unsavedPlaces) {
    sendWhileLeaving('PUT', `${place}/progress`, { progress: readProgress(place) })
  }
}

function scheduleSending(place: ProgressPlace, pauseInMilliseconds: number) {
  if (!scheduledPlaces.has(place)) {
    scheduledPlaces.add(place)
    setTimeout(() => sendProgress(place), pauseInMilliseconds)
  }
}

async function sendProgress(place: ProgressPlace) {
  if (!unsavedPlaces.has(place)) {
    scheduledPlaces.delete(place)
    return
  }
  const progress = readProgress(place)
  try {
    await sendRequest<void>('PUT', `${place}/progress`, { progress })
    scheduledPlaces.delete(place)
    savingProblems.delete(place)
    if (readProgress(place) === progress) {
      unsavedPlaces.delete(place)
    } else {
      scheduleSending(place, pauseBetweenSavesInMilliseconds)
    }
  } catch (error) {
    scheduledPlaces.delete(place)
    if (!unsavedPlaces.has(place)) {
      return
    }
    savingProblems.set(place, describeError(error))
    const isRefused = error instanceof ServerError && error.status < 500
    if (!isRefused || readProgress(place) !== progress) {
      scheduleSending(place, pauseAfterFailureInMilliseconds)
    }
  }
}
