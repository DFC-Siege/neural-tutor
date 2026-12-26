import { expect, test } from 'vitest'
import { finishWriting, mentionsJapanese, writeInScript, type WritingScript } from './kana'

function typeText(text: string, script: WritingScript, existingText = '') {
  const writtenText = [...text].reduce(
    (written, key) => writeInScript(written + key, script),
    existingText,
  )
  return finishWriting(writtenText, script)
}

test.each([
  ['konnichiha', 'hiragana', 'こんにちは'],
  ['konnnichiha', 'hiragana', 'こんにちは'],
  ['hon', 'hiragana', 'ほん'],
  ['honn', 'hiragana', 'ほん'],
  ['konna', 'hiragana', 'こんな'],
  ["shin'you", 'hiragana', 'しんよう'],
  ['gakkou', 'hiragana', 'がっこう'],
  ['Toukyou', 'hiragana', 'とうきょう'],
  ['ko-hi-', 'katakana', 'コーヒー'],
  ['hon pan.', 'hiragana', 'ほん ぱん。'],
  ['pan', 'katakana', 'パン'],
  ['mizu', 'latin', 'mizu'],
] as const)('typing %s in %s gives %s', (text, script, expected) => {
  expect(typeText(text, script)).toBe(expected)
})

test('earlier text stays as it was written', () => {
  expect(typeText('wonomu', 'hiragana', 'コーヒー')).toBe('コーヒーをのむ')
  expect(typeText(' mizu', 'hiragana', 'water means')).toBe('water means みず')
  expect(finishWriting('water in', 'hiragana')).toBe('water in')
})

test('only questions about Japanese offer kana', () => {
  expect(mentionsJapanese('Write "ka" in hiragana')).toBe(true)
  expect(mentionsJapanese('What does みず mean?')).toBe(true)
  expect(mentionsJapanese('Balance H2 + O2')).toBe(false)
})
