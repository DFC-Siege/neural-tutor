import { expect, test } from 'vitest'
import type { LanguageCode } from '../localization/translate'
import type { PracticeCard } from './practice_card'
import { isTypedAnswerCorrect } from './typed_answer'

const card: PracticeCard = {
  id: 'card',
  subject_id: 'subject',
  language_code: null,
  category: '',
  front: '',
  back: '',
  pronunciation: '',
  example: '',
  example_translation: '',
  level: 'unfamiliar',
  next_review_at: '2026-01-01T00:00:00Z',
}

test.each<[string, string, LanguageCode]>([
  ['the house / café (building)', 'House', 'en'],
  ['the house / café (building)', ' cafe ', 'en'],
  ['house', 'the house', 'en'],
  ['to eat', 'eat', 'en'],
  ['big/large', 'large', 'en'],
  ['he or she', 'she', 'en'],
  ['het huis', 'huis', 'nl'],
  ['groot of klein', 'klein', 'nl'],
  ['das Haus', 'haus', 'de'],
  ['groß oder klein', 'gross', 'de'],
  ['l’eau', 'eau', 'fr'],
  ['œuf', 'oeuf', 'fr'],
  ['¿Qué?', 'que', 'es'],
  ['don’t', "don't", 'en'],
  ['はい、ええ', 'はい', 'en'],
  ['水（みず）', '水', 'en'],
  ['ありがとう。', 'ありがとう', 'en'],
  ['9,81', '9,81', 'en'],
])('“%s” accepts “%s”', (back, answer, language) => {
  expect(isTypedAnswerCorrect({ ...card, back }, answer, language)).toBe(true)
})

test.each<[string, string, LanguageCode]>([
  ['the house (building)', '', 'en'],
  ['the house (building)', 'building', 'en'],
  ['house', 'hous', 'en'],
  ['cup of tea', 'cup', 'en'],
  ['das Haus', 'der Haus', 'de'],
  ['が', 'か', 'en'],
  ['мой', 'мои', 'en'],
  ['9,81', '9', 'en'],
  ['1/2', '1', 'en'],
  ['m/s', 'm', 'en'],
  ['3.14', '314', 'en'],
  ['5!', '5', 'en'],
  ["médaille d'or", 'médaille d', 'fr'],
])('“%s” refuses “%s”', (back, answer, language) => {
  expect(isTypedAnswerCorrect({ ...card, back }, answer, language)).toBe(false)
})
