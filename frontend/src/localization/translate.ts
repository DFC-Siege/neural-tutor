import { ref, shallowRef } from 'vue'
import type dutch from './translations/dutch.json'

export type TranslationKey = keyof typeof dutch

export type Translations = Record<TranslationKey, string>

export type LanguageCode = 'en' | 'nl' | 'de' | 'fr' | 'es'

type TranslationValues = Record<string, string | number>

export const languageNames: Record<LanguageCode, string> = {
  en: 'English',
  nl: 'Nederlands',
  de: 'Deutsch',
  fr: 'Français',
  es: 'Español',
}

const translationLoaders: Record<Exclude<LanguageCode, 'en'>, () => Promise<Translations>> = {
  nl: async () => (await import('./translations/dutch.json')).default,
  de: async () => (await import('./translations/german.json')).default,
  fr: async () => (await import('./translations/french.json')).default,
  es: async () => (await import('./translations/spanish.json')).default,
}

export const shownLanguage = ref<LanguageCode>('en')
const translations = shallowRef<Partial<Translations>>({})

export async function showLanguage(language: LanguageCode) {
  translations.value = language === 'en' ? {} : await translationLoaders[language]()
  shownLanguage.value = language
  document.documentElement.lang = language
}

export function translate(text: TranslationKey, values: TranslationValues = {}): string {
  return (translations.value[text] ?? text).replaceAll(/\{(\w+)\}/g, (placeholder, name) =>
    String(values[name] ?? placeholder),
  )
}

export function translateIfKnown(text: string): string {
  const knownTexts: Record<string, string | undefined> = translations.value
  const [summary = '', ...details] = text.split(': ')
  return knownTexts[text] ?? [knownTexts[summary] ?? summary, ...details].join(': ')
}

export function formatDate(date: string): string {
  return new Date(date).toLocaleDateString(shownLanguage.value)
}
