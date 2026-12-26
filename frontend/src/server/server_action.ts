import { ref } from 'vue'
import { describeError } from './request'

export type ActionState =
  | { status: 'idle' }
  | { status: 'running' }
  | { status: 'failed'; message: string }

export type ActionOutcome = 'succeeded' | 'failed' | 'skipped'

export function useServerAction() {
  const state = ref<ActionState>({ status: 'idle' })

  async function runAction(action: () => Promise<void>): Promise<ActionOutcome> {
    if (state.value.status === 'running') {
      return 'skipped'
    }
    state.value = { status: 'running' }
    try {
      await action()
      state.value = { status: 'idle' }
      return 'succeeded'
    } catch (error) {
      state.value = { status: 'failed', message: describeError(error) }
      return 'failed'
    }
  }

  return { state, runAction }
}
