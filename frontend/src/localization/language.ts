import { ref } from 'vue'
import { sendRequest } from '../server/request'
import { languageNames, showLanguage, type LanguageCode } from './translate'

const storageKey = 'language'

export const shownChoice = ref<LanguageCode | null>(null)

export function readStoredLanguage(): LanguageCode | null {
  return findSupportedLanguage([localStorage.getItem(storageKey) ?? '']) ?? null
}

export async function applyLanguage(language: LanguageCode | null) {
  await showLanguage(language ?? findSupportedLanguage(navigator.languages) ?? 'en')
  shownChoice.value = language
  localStorage.setItem(storageKey, language ?? '')
}

export async function saveLanguage(language: LanguageCode | null) {
  await sendRequest<void>('PUT', '/account/language', { language })
  await applyLanguage(language)
}

export function findSupportedLanguage(wantedCodes: readonly string[]): LanguageCode | undefined {
  const supportedCodes = Object.keys(languageNames) as LanguageCode[]
  return wantedCodes
    .map((wantedCode) => supportedCodes.find((code) => code === wantedCode.split('-')[0]))
    .find((code) => code !== undefined)
}
