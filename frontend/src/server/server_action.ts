import { ref } from 'vue'
import { describeError } from './request'

export type ActionState =
  | { status: 'idle' }
  | { status: 'running' }
  | { status: 'failed'; message: string }

export type ActionOutcome = 'succeeded' | 'failed' | 'cancelled' | 'skipped'

export function useServerAction() {
  const state = ref<ActionState>({ status: 'idle' })
  let abortController = new AbortController()

  async function runAction(
    action: (cancellation: AbortSignal) => Promise<void>,
  ): Promise<ActionOutcome> {
    if (state.value.status === 'running') {
      return 'skipped'
    }
    state.value = { status: 'running' }
    abortController = new AbortController()
    const cancellation = abortController.signal
    try {
      await action(cancellation)
      state.value = { status: 'idle' }
      return 'succeeded'
    } catch (error) {
      if (cancellation.aborted) {
        state.value = { status: 'idle' }
        return 'cancelled'
      }
      state.value = { status: 'failed', message: describeError(error) }
      return 'failed'
    }
  }

  function cancelAction() {
    abortController.abort()
  }

  return { state, runAction, cancelAction }
}
