import { ref } from 'vue'

type DrawerState = 'open' | 'closed'

const storageKey = 'question_drawer'

export const questionDrawer = ref<DrawerState>(
  localStorage.getItem(storageKey) === 'closed' ? 'closed' : 'open',
)

export function setQuestionDrawer(state: DrawerState) {
  questionDrawer.value = state
  localStorage.setItem(storageKey, state)
}
