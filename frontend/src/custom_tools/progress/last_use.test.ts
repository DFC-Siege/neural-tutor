import { expect, test } from 'vitest'
import { findLastUse } from './last_use'

function createUse(id: string, savedAt: string | null) {
  return { id, progress_saved_at: savedAt }
}

test('a tool continues where it was used last, or else in its newest lesson', () => {
  const uses = [createUse('hat', '2026-12-02T10:00:00Z'), createUse('scarf', null)]
  expect(findLastUse(uses)?.id).toBe('hat')
  expect(findLastUse([createUse('hat', null), createUse('scarf', null)])?.id).toBe('scarf')
  expect(findLastUse([])).toBeUndefined()
})
