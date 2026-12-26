export function readLocale(languageCode: string): Intl.Locale | undefined {
  try {
    return new Intl.Locale(languageCode.replaceAll('_', '-'))
  } catch {
    return undefined
  }
}
