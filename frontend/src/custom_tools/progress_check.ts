import { onBeforeUnmount, onMounted } from 'vue'

const checkIntervalInMilliseconds = 5_000

export function useProgressCheck(isInProgress: () => boolean, reload: () => Promise<void>) {
  let checkTimer: number | undefined

  onMounted(() => {
    checkTimer = window.setInterval(checkProgress, checkIntervalInMilliseconds)
  })
  onBeforeUnmount(() => window.clearInterval(checkTimer))

  async function checkProgress() {
    if (document.visibilityState === 'visible' && isInProgress()) {
      await reload().catch(() => undefined)
    }
  }
}
