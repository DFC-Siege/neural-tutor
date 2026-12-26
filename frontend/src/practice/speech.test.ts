import { expect, test } from 'vitest'
import { findVoice } from './speech'

const voices = [{ lang: 'en-US' }, { lang: 'pt-PT' }, { lang: 'pt_BR' }, { lang: 'ja' }]

test('a voice of the same region is preferred over one of the same language', () => {
  expect(findVoice(voices, 'pt-BR')?.lang).toBe('pt_BR')
  expect(findVoice(voices, 'ja-JP')?.lang).toBe('ja')
})

test('a voice of another language is never used', () => {
  expect(findVoice(voices, 'ko-KR')).toBeUndefined()
})
