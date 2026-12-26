import { expect, it } from 'vitest'
import { expandShortHexColor } from './color'

it('expands the short colors that production builds contain', () => {
  expect(expandShortHexColor('#fa0')).toBe('#ffaa00')
  expect(expandShortHexColor('#ffaa00')).toBe('#ffaa00')
})
