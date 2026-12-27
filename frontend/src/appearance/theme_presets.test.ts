import { expect, test } from 'vitest'
import { calculateContrast } from './contrast'
import { themePresets } from './theme_presets'

test.each(themePresets)('$name is readable', ({ colors }) => {
  for (const background of [colors.background, colors.surface]) {
    for (const text of [
      colors.content,
      colors.muted,
      colors.accent,
      colors.error,
      colors.highlight,
    ]) {
      expect(calculateContrast(text, background), `${text} on ${background}`).toBeGreaterThan(4.5)
    }
  }
  expect(calculateContrast(colors['on-accent'], colors.accent)).toBeGreaterThan(4.5)
})
