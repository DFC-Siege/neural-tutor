import { onActivated, onBeforeUnmount, onDeactivated, onMounted } from 'vue'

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

  const startListening = () => window.addEventListener('keydown', handleKeydown)
  const stopListening = () => window.removeEventListener('keydown', handleKeydown)

  onMounted(startListening)
  onActivated(startListening)
  onDeactivated(stopListening)
  onBeforeUnmount(stopListening)
}

function usesKeyItself({ key, target }: KeyboardEvent): boolean {
  const selector =
    key === ' ' ? 'input, textarea, select, button, a, summary' : 'input, textarea, select'
  return target instanceof HTMLElement && target.matches(selector)
}
