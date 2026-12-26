import { expect, test } from 'vitest'
import { findVoice } from './browser_voice'
import { describeLanguage, guessLanguages } from './language_guess'
import { splitText } from './text_parts'

const voices = [{ lang: 'en-US' }, { lang: 'pt-PT' }, { lang: 'pt_BR' }, { lang: 'ja' }]

test('a voice of the same region is preferred over one of the same language', () => {
  expect(findVoice(voices, 'pt-BR')?.lang).toBe('pt_BR')
  expect(findVoice(voices, 'ja-JP')?.lang).toBe('ja')
})

test('a voice of another language is never used', () => {
  expect(findVoice(voices, 'ko-KR')).toBeUndefined()
})

test('long texts are read in parts that end with a sentence', () => {
  const sentence = `${'word '.repeat(50).trim()}. `
  const parts = splitText(sentence.repeat(3))
  expect(parts).toHaveLength(3)
  expect(parts.every((part) => part.endsWith('word.'))).toBe(true)
  expect(splitText('水をください。はい。')).toEqual(['水をください。はい。'])
  expect(splitText(`${'long '.repeat(200)}`).every((part) => part.length <= 400)).toBe(true)
  expect(splitText('あ'.repeat(900)).map((part) => part.length)).toEqual([400, 400, 100])
  expect(splitText('It costs 3.50 euros')).toEqual(['It costs 3.50 euros'])
})

test('the language of a selection follows its script, the lesson and the cards', async () => {
  const lesson = 'The bill is what you ask for when you want to pay in a restaurant in Spain.'
  expect(await guessLanguages('La cuenta', lesson, ['es-ES'])).toEqual(['en', 'es-ES'])
  expect(await guessLanguages('水', lesson, ['ja-JP'])).toEqual(['ja-JP'])
  expect(await guessLanguages('水 (mizu)', lesson, ['ja-JP'])).toEqual(['en', 'ja-JP'])
  expect(await guessLanguages('Привет, как дела?', lesson, [])).toEqual(['ru'])
  expect(await guessLanguages('the bill', lesson, ['en-US'])).toEqual(['en-US'])
  expect(describeLanguage('es-ES')).toBe('Spanish')
})
