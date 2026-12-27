import { onBeforeUnmount, onMounted, ref } from 'vue'
import { isBeingMade, loadCustomTools, type CustomToolUse } from './custom_tool'

const checkIntervalInMilliseconds = 5_000

export function useSubjectTools(subjectId: string) {
  const customTools = ref<CustomToolUse[]>([])
  let checkTimer: number | undefined

  onMounted(() => {
    checkTimer = window.setInterval(checkProgress, checkIntervalInMilliseconds)
  })
  onBeforeUnmount(() => window.clearInterval(checkTimer))

  async function reloadCustomTools() {
    customTools.value = await loadCustomTools(subjectId)
  }

  async function checkProgress() {
    if (document.visibilityState === 'visible' && customTools.value.some(isBeingMade)) {
      await reloadCustomTools().catch(() => undefined)
    }
  }

  return { customTools, reloadCustomTools }
}
