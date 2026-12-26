import { onBeforeUnmount, onMounted } from 'vue'

export type KeyboardShortcuts = Record<string, () => void>

export function useKeyboardShortcuts(shortcuts: KeyboardShortcuts) {
  function handleKeydown(event: KeyboardEvent) {
    const shortcut = shortcuts[event.key]
    const hasModifier = event.ctrlKey || event.metaKey || event.altKey
    if (shortcut === undefined || hasModifier || usesKeyItself(event)) {
      return
    }
    event.preventDefault()
    shortcut()
  }

  onMounted(() => window.addEventListener('keydown', handleKeydown))
  onBeforeUnmount(() => window.removeEventListener('keydown', handleKeydown))
}

function usesKeyItself({ key, target }: KeyboardEvent): boolean {
  const selector = key === ' ' ? 'input, textarea, select, button, a' : 'input, textarea, select'
  return target instanceof HTMLElement && target.matches(selector)
}
