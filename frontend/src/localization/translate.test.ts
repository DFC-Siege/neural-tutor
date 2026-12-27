import { expect, test } from 'vitest'
import { findSupportedLanguage } from './language'
import dutch from './translations/dutch.json'
import french from './translations/french.json'
import german from './translations/german.json'
import spanish from './translations/spanish.json'
import { translate, translateIfKnown } from './translate'

function findPlaceholders(text: string) {
  return (text.match(/\{\w+\}/g) ?? []).sort()
}

test.each(Object.entries({ dutch, german, french, spanish }))(
  '%s translates every text and keeps its placeholders',
  (_, translations) => {
    expect(Object.keys(translations)).toEqual(Object.keys(dutch))
    for (const [text, translation] of Object.entries(translations)) {
      expect(translation).not.toBe('')
      expect(findPlaceholders(translation)).toEqual(findPlaceholders(text))
    }
  },
)

test('values are filled in, and texts that look like placeholders are left alone', () => {
  expect(translate('Remove {name}?', { name: '{name} $&' })).toBe('Remove {name} $&?')
  expect(translateIfKnown('An unknown message')).toBe('An unknown message')
})

test('the first supported language of the browser is used', () => {
  expect(findSupportedLanguage(['ja', 'nl-BE', 'en'])).toBe('nl')
  expect(findSupportedLanguage(['ja'])).toBeUndefined()
})
