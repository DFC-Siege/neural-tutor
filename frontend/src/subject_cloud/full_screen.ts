import { onBeforeUnmount, onMounted, ref, type Ref } from 'vue'

export function useFullScreen(element: Readonly<Ref<HTMLElement | null>>) {
  const isFullScreen = ref(false)
  const isInAndroidApp = 'Capacitor' in window
  const canHideBrowser = document.fullscreenEnabled && !isInAndroidApp

  onMounted(() => document.addEventListener('fullscreenchange', followBrowser))
  onBeforeUnmount(() => document.removeEventListener('fullscreenchange', followBrowser))

  function followBrowser() {
    isFullScreen.value = document.fullscreenElement === element.value
  }

  async function toggleFullScreen() {
    if (!canHideBrowser) {
      isFullScreen.value = !isFullScreen.value
    } else if (isFullScreen.value) {
      await document.exitFullscreen()
    } else {
      await element.value?.requestFullscreen()
    }
  }

  return { isFullScreen, toggleFullScreen }
}
