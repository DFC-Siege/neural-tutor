import { onBeforeUnmount, onMounted } from 'vue'

const checkIntervalInMilliseconds = 5_000

export function useProgressCheck(isInProgress: () => boolean, reload: () => Promise<void>) {
  let checkTimer: number | undefined

  onMounted(() => {
    checkTimer = window.setInterval(checkProgress, checkIntervalInMilliseconds)
    document.addEventListener('visibilitychange', checkProgress)
  })
  onBeforeUnmount(() => {
    window.clearInterval(checkTimer)
    document.removeEventListener('visibilitychange', checkProgress)
  })

  async function checkProgress() {
    if (isInProgress()) {
      await reload().catch(() => undefined)
    }
  }
}
