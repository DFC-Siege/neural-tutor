import { ref } from 'vue'
import { isBeingMade, loadCustomTools, type CustomToolUse } from './custom_tool'
import { useProgressCheck } from './progress_check'

export function useSubjectTools(subjectId: string) {
  const customTools = ref<CustomToolUse[]>([])

  async function reloadCustomTools() {
    customTools.value = await loadCustomTools(subjectId)
  }

  useProgressCheck(() => customTools.value.some(isBeingMade), reloadCustomTools)

  return { customTools, reloadCustomTools }
}
