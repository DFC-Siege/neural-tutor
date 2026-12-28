import { ref } from 'vue'
import { describeError, sendRequest, sendWhileLeaving } from './request'

const pauseBeforeSavingInMilliseconds = 500

export function createDelayedSaving<Value>(path: string, readValue: () => Value) {
  const problem = ref<string>()
  let unsavedValue: Value | undefined
  let savingTimer: number | undefined
  let lastSave = Promise.resolve()

  function schedule() {
    unsavedValue = readValue()
    window.clearTimeout(savingTimer)
    savingTimer = window.setTimeout(() => {
      lastSave = lastSave.then(save)
    }, pauseBeforeSavingInMilliseconds)
  }

  function saveBeforeLeaving() {
    if (unsavedValue !== undefined) {
      sendWhileLeaving('PUT', path, unsavedValue)
    }
  }

  async function save() {
    const savedValue = JSON.stringify(readValue())
    try {
      await sendRequest<void>('PUT', path, readValue())
      problem.value = undefined
      if (JSON.stringify(readValue()) === savedValue) {
        unsavedValue = undefined
      }
    } catch (error) {
      problem.value = describeError(error)
    }
  }

  return { problem, schedule, saveBeforeLeaving }
}
