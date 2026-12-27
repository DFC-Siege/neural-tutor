import type { ToolInput } from './custom_tool'
import frameTemplate from './tool_frame.html?raw'

export type FrameMessage =
  | { kind: 'started' }
  | { kind: 'resized'; height: number }
  | { kind: 'progressed'; progress: unknown }
  | { kind: 'crashed'; message: string }

const colorVariables = [
  '--color-content',
  '--color-muted',
  '--color-border',
  '--color-accent',
  '--color-surface',
  '--color-first-curve',
  '--color-second-curve',
  '--color-third-curve',
]
const otherVariables = ['--font-sans', '--radius-control']
const maximumHeight = 1200

export function readTheme(): Record<string, string> {
  const style = getComputedStyle(document.documentElement)
  return {
    'color-scheme': style.colorScheme,
    ...Object.fromEntries(colorVariables.map((name) => [name, resolveColor(name)])),
    ...Object.fromEntries(otherVariables.map((name) => [name, style.getPropertyValue(name)])),
  }
}

function resolveColor(variable: string) {
  const sample = document.createElement('span')
  sample.style.color = `var(${variable})`
  document.body.append(sample)
  const { color } = getComputedStyle(sample)
  sample.remove()
  return color
}

export function createFrameDocument(
  code: string,
  inputs: ToolInput[],
  theme: Record<string, string>,
  savedProgress: unknown,
) {
  const inputValues = Object.fromEntries(inputs.map(({ name, value }) => [name, value]))
  const content = JSON.stringify({ code, inputs: inputValues, theme, savedProgress }).replaceAll(
    '<',
    '\\u003c',
  )
  return frameTemplate.replace('TOOL_CONTENT', () => content)
}

export function parseFrameMessage(data: unknown): FrameMessage | undefined {
  if (typeof data !== 'object' || data === null || !('kind' in data)) {
    return undefined
  }
  if (data.kind === 'started') {
    return { kind: 'started' }
  }
  if (data.kind === 'resized' && 'height' in data && Number.isFinite(data.height)) {
    return { kind: 'resized', height: Math.min(Math.ceil(Number(data.height)), maximumHeight) }
  }
  if (data.kind === 'progressed' && 'progress' in data) {
    return parseProgress(String(data.progress))
  }
  if (data.kind === 'crashed' && 'message' in data) {
    return { kind: 'crashed', message: String(data.message) }
  }
  return undefined
}

function parseProgress(text: string): FrameMessage | undefined {
  try {
    return { kind: 'progressed', progress: JSON.parse(text) }
  } catch {
    return undefined
  }
}
