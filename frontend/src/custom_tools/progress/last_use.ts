import type { CustomToolUse } from '../custom_tool'

export function findLastUse<Use extends Pick<CustomToolUse, 'progress_saved_at'>>(
  toolUses: Use[],
): Use | undefined {
  return toolUses.reduce<Use | undefined>((lastUse, toolUse) => {
    const lastTime = Date.parse(lastUse?.progress_saved_at ?? '') || 0
    const time = Date.parse(toolUse.progress_saved_at ?? '') || 0
    return time >= lastTime ? toolUse : lastUse
  }, undefined)
}
