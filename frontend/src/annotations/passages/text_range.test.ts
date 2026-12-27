import { expect, test } from 'vitest'
import { extendOverOverlaps, locatePassage, trimRange } from './text_range'

test('spaces around a selection are left out', () => {
  expect(trimRange('one two three', { start_position: 3, end_position: 8 })).toEqual({
    start_position: 4,
    end_position: 7,
  })
})

test('a selection grows over the highlights it touches', () => {
  const existingRanges = [
    { start_position: 0, end_position: 6 },
    { start_position: 9, end_position: 14 },
    { start_position: 20, end_position: 30 },
  ]
  expect(extendOverOverlaps({ start_position: 4, end_position: 10 }, existingRanges)).toEqual({
    start_position: 0,
    end_position: 14,
  })
})

test('a passage is found again after the text around it changed', () => {
  const passage = { start_position: 4, end_position: 7, quote: 'two' }
  expect(locatePassage('one two', passage)).toMatchObject({ start_position: 4 })
  expect(locatePassage('two, once two, two', passage)).toEqual({
    start_position: 0,
    end_position: 3,
  })
  expect(locatePassage('nothing left', passage)).toBeUndefined()
})
