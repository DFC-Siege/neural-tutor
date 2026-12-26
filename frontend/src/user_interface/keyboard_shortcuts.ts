import { onBeforeUnmount, onMounted } from 'vue'

export type KeyboardShortcuts = Record<string, () => void>

export function useKeyboardShortcuts(shortcuts: KeyboardShortcuts) {
  function handleKeydown(event: KeyboardEvent) {
    const shortcut = shortcuts[event.key]
    const hasModifier = event.ctrlKey || event.metaKey || event.altKey
    if (shortcut === undefined || hasModifier || isTyping(event.target)) {
      return
    }
    event.preventDefault()
    shortcut()
  }

  onMounted(() => window.addEventListener('keydown', handleKeydown))
  onBeforeUnmount(() => window.removeEventListener('keydown', handleKeydown))
}

function isTyping(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && target.matches('input, textarea, select')
}
