import { shownLanguage } from '../localization/translate'
import { readLocale } from './locale'

const scriptPatterns: Record<string, RegExp> = {
  Jpan: /[\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Han}]/u,
  Kore: /[\p{Script=Hangul}\p{Script=Han}]/u,
  Hans: /\p{Script=Han}/u,
  Hant: /\p{Script=Han}/u,
}

export async function guessLanguages(
  text: string,
  surroundingText: string,
  taughtLanguageCodes: string[],
): Promise<string[]> {
  const { detect } = await import('tinyld/light')
  const languageCodes = [detect(surroundingText), ...taughtLanguageCodes].filter(
    (code) => code !== '',
  )
  const codesByLanguage = new Map(
    languageCodes.map((code) => [readLocale(code)?.language ?? code, code]),
  )
  const matchingCodes = [...codesByLanguage.values()].filter((code) => isWrittenIn(text, code))
  if (matchingCodes.length > 0) {
    return matchingCodes
  }
  const detectedCode = detect(text)
  return detectedCode === '' ? [] : [detectedCode]
}

export function describeLanguage(languageCode: string): string {
  const names = new Intl.DisplayNames([shownLanguage.value], { type: 'language' })
  return names.of(readLocale(languageCode)?.language ?? 'und') ?? languageCode
}

function isWrittenIn(text: string, languageCode: string): boolean {
  const script = readLocale(languageCode)?.maximize().script
  return (
    script !== undefined &&
    (scriptPatterns[script] ?? new RegExp(`\\p{Script=${script}}`, 'u')).test(text)
  )
}
