import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { readProgress, receiveProgress, saveProgress, savingProblems } from './saved_progress'

const place = '/custom-tools/hat'
const sentProgress: unknown[] = []
let status = 204

beforeEach(() => {
  vi.useFakeTimers()
  sentProgress.length = 0
  vi.stubGlobal('fetch', async (_: string, { body }: { body: string }) => {
    sentProgress.push(JSON.parse(body).progress)
    return new Response(null, { status })
  })
})

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

test('quick changes are saved together, and the last one always arrives', async () => {
  for (const row of [1, 2, 3]) {
    saveProgress(place, { row })
  }
  receiveProgress(place, { row: 0 })
  expect(readProgress(place)).toEqual({ row: 3 })
  vi.advanceTimersByTime(1_000)
  saveProgress(place, { row: 4 })
  await vi.runAllTimersAsync()
  expect(sentProgress).toEqual([{ row: 3 }, { row: 4 }])
  receiveProgress(place, { row: 5 })
  expect(readProgress(place)).toEqual({ row: 5 })
})

test('a failed save is tried again and never replaced by older progress', async () => {
  status = 500
  saveProgress(place, { row: 6 })
  await vi.advanceTimersByTimeAsync(1_000)
  expect(savingProblems.get(place)).toBe('Something went wrong')
  receiveProgress(place, { row: 5 })
  expect(readProgress(place)).toEqual({ row: 6 })
  status = 204
  await vi.runAllTimersAsync()
  expect(sentProgress).toEqual([{ row: 6 }, { row: 6 }])
  expect(savingProblems.has(place)).toBe(false)
})

test('refused progress is not sent again until it changes', async () => {
  status = 422
  saveProgress(place, 'too large')
  await vi.runAllTimersAsync()
  expect(sentProgress).toEqual(['too large'])
  status = 204
  saveProgress(place, 'small')
  await vi.runAllTimersAsync()
  expect(sentProgress).toEqual(['too large', 'small'])
  expect(savingProblems.has(place)).toBe(false)
})
