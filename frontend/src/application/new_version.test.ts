import { expect, test } from 'vitest'
import { findVersion } from './new_version'

test('the version of a page is its script', () => {
  const page = '<script type="module" crossorigin src="/assets/index-BJCbL2rR.js"></script>'
  expect(findVersion(page)).toBe('/assets/index-BJCbL2rR.js')
  expect(findVersion('<script type="module" src="/src/main.ts"></script>')).toBeUndefined()
  expect(findVersion('<h1>502 Bad Gateway</h1>')).toBeUndefined()
})
