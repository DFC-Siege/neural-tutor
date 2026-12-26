import { ref, watch } from 'vue'
import { calculateLuminance } from './contrast'
import { colorNames, themePresets, type ThemeColors } from './theme_presets'

export type ColorChoice =
  | { source: 'system' }
  | { source: 'preset'; presetName: string }
  | { source: 'custom'; colors: ThemeColors }

export type Appearance = {
  colorChoice: ColorChoice
  roundingInRem: number
  spacingInRem: number
  fontFamily: string
}

export const fontFamilies: Record<string, string> = {
  System: 'system-ui, sans-serif',
  Serif: 'ui-serif, Georgia, serif',
  Rounded: 'ui-rounded, Nunito, Quicksand, system-ui, sans-serif',
  Monospace: 'ui-monospace, "JetBrains Mono", monospace',
}

const storageKey = 'appearance'
const darkestLightBackground = 0.4

export const defaultAppearance: Appearance = {
  colorChoice: { source: 'system' },
  roundingInRem: 0.375,
  spacingInRem: 0.25,
  fontFamily: 'System',
}

export const appearance = ref<Appearance>(loadAppearance())

watch(
  appearance,
  (changedAppearance) => {
    localStorage.setItem(storageKey, JSON.stringify(changedAppearance))
    applyAppearance(changedAppearance)
  },
  { deep: true },
)

function loadAppearance(): Appearance {
  try {
    return { ...defaultAppearance, ...JSON.parse(localStorage.getItem(storageKey) ?? '{}') }
  } catch {
    return { ...defaultAppearance }
  }
}

export function readCurrentColors(): ThemeColors {
  const style = getComputedStyle(document.documentElement)
  return Object.fromEntries(
    colorNames.map((name) => [name, style.getPropertyValue(`--color-${name}`).trim()]),
  ) as ThemeColors
}

export function applyAppearance({
  colorChoice,
  roundingInRem,
  spacingInRem,
  fontFamily,
}: Appearance) {
  const style = document.documentElement.style
  style.setProperty('--radius-control', `${roundingInRem}rem`)
  style.setProperty('--spacing', `${spacingInRem}rem`)
  style.setProperty('--font-sans', fontFamilies[fontFamily] ?? '')

  const colors = findChosenColors(colorChoice)
  for (const name of colorNames) {
    style.setProperty(`--color-${name}`, colors?.[name] ?? '')
  }
  style.colorScheme = colors === undefined ? '' : describeColorScheme(colors)
}

function findChosenColors(choice: ColorChoice): ThemeColors | undefined {
  switch (choice.source) {
    case 'system':
      return undefined
    case 'preset':
      return themePresets.find(({ name }) => name === choice.presetName)?.colors
    case 'custom':
      return choice.colors
  }
}

function describeColorScheme(colors: ThemeColors): 'light' | 'dark' {
  return calculateLuminance(colors.background) > darkestLightBackground ? 'light' : 'dark'
}
