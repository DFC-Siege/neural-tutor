import { onBeforeUnmount, onMounted, ref } from 'vue'
import { createDelayedSaving } from '../server/delayed_saving'
import { sendRequest } from '../server/request'

export const practiceWays = ['recognize', 'recall', 'type'] as const

export type PracticeWay = (typeof practiceWays)[number]

export type PracticeChoice = { way: PracticeWay; categories: string[] }

export function usePracticeChoice(subjectId: string) {
  const path = `/subjects/${subjectId}/practice-choice`
  const choice = ref<PracticeChoice>()
  const saving = createDelayedSaving(path, () => choice.value)

  async function load() {
    const savedChoice = await sendRequest<PracticeChoice>('GET', path).catch(() => undefined)
    choice.value ??= savedChoice ?? { way: 'recognize', categories: [] }
  }

  function change(newChoice: PracticeChoice) {
    choice.value = newChoice
    saving.schedule()
  }

  onMounted(() => {
    window.addEventListener('pagehide', saving.saveBeforeLeaving)
    void load()
  })
  onBeforeUnmount(() => {
    window.removeEventListener('pagehide', saving.saveBeforeLeaving)
    saving.saveBeforeLeaving()
  })

  return { choice, change }
}
