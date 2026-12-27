import { ref } from 'vue'
import { isBeingMade, loadCustomTools, type CustomToolUse } from './custom_tool'
import { useProgressCheck } from './progress_check'

export function useSubjectTools(subjectId: string) {
  const customTools = ref<CustomToolUse[]>([])
  const finishedTool = ref<CustomToolUse>()

  async function reloadCustomTools() {
    const unfinishedIds = customTools.value.filter(isBeingMade).map(({ id }) => id)
    customTools.value = await loadCustomTools(subjectId)
    finishedTool.value =
      customTools.value.find(
        ({ id, tool }) => tool.status === 'usable' && unfinishedIds.includes(id),
      ) ?? finishedTool.value
  }

  useProgressCheck(() => customTools.value.some(isBeingMade), reloadCustomTools)

  return { customTools, finishedTool, reloadCustomTools }
}
