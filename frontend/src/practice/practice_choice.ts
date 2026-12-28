import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { createDelayedSaving } from '../server/delayed_saving'
import { describeError, sendRequest } from '../server/request'

export const practiceWays = ['recognize', 'recall', 'type'] as const

export type PracticeWay = (typeof practiceWays)[number]

export type PracticeChoice = { way: PracticeWay; categories: string[] }

export function usePracticeChoice(subjectId: string) {
  const path = `/subjects/${subjectId}/practice-choice`
  const choice = ref<PracticeChoice>()
  const saving = createDelayedSaving(path, () => choice.value)

  const loadingProblem = ref<string>()
  const problem = computed(() => loadingProblem.value ?? saving.problem.value)

  async function load() {
    try {
      choice.value = await sendRequest<PracticeChoice>('GET', path)
    } catch (error) {
      loadingProblem.value = describeError(error)
      choice.value = { way: 'recognize', categories: [] }
    }
  }

  function change(newChoice: PracticeChoice) {
    choice.value = newChoice
    if (loadingProblem.value === undefined) {
      saving.schedule()
    }
  }

  onMounted(() => {
    window.addEventListener('pagehide', saving.saveBeforeLeaving)
    void load()
  })
  onBeforeUnmount(() => {
    window.removeEventListener('pagehide', saving.saveBeforeLeaving)
    saving.saveBeforeLeaving()
  })

  return { choice, problem, change }
}
