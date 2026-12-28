import type { LanguageCode } from '../localization/translate'
import type { PracticeCard } from './practice_card'

const alternativeWords: Record<LanguageCode, RegExp> = {
  en: /\s+or\s+/i,
  nl: /\s+of\s+/i,
  de: /\s+oder\s+/i,
  fr: /\s+ou\s+/i,
  es: /\s+[ou]\s+/i,
}

const leadingArticle =
  /^(?:(?:the|an?|to|de|het|een|der|die|das|den|ein|eine|le|la|les|une?|el|los|las|una|unos|unas)\s+|l['’])(?=\S)/

export function isTypedAnswerCorrect(
  { back }: PracticeCard,
  typedAnswer: string,
  language: LanguageCode,
): boolean {
  const answer = normalize(typedAnswer)
  const answerWithoutArticle = normalize(typedAnswer, 'without article')
  return listAcceptedAnswers(back, language).some((accepted) => {
    const acceptedText = normalize(accepted)
    const acceptedWithoutArticle = normalize(accepted, 'without article')
    const answersToAccept =
      acceptedText === acceptedWithoutArticle ? [answer, answerWithoutArticle] : [answer]
    return (
      answer !== '' && (answer === acceptedText || answersToAccept.includes(acceptedWithoutArticle))
    )
  })
}

function listAcceptedAnswers(back: string, language: LanguageCode): string[] {
  const text = back.replace(/[、；，／・]/g, '; ').normalize('NFKC')
  const withoutRemarks = text.replace(/\([^)]*\)/g, ' ')
  const alternatives = withoutRemarks
    .split(/[/,;]\s+|\s+\/|(?<=\p{L}{3})\/(?=\p{L}{3})/u)
    .flatMap((alternative) => alternative.split(alternativeWords[language]))
  return [back, withoutRemarks, ...alternatives]
}

function normalize(text: string, article: 'with article' | 'without article' = 'with article') {
  const plainText = text
    .normalize('NFKC')
    .toLowerCase()
    .replace(/ß/g, 'ss')
    .replace(/œ/g, 'oe')
    .replace(/æ/g, 'ae')
    .normalize('NFD')
    .replace(/(\p{Script=Latin})\p{M}+/gu, '$1')
    .normalize('NFC')
    .replace(/[*$"“”„«»¿¡]/g, '')
    .replace(/(?<!\d)[.!?。…]+\s*$/, '')
    .trim()
  const wantedText =
    article === 'without article' ? plainText.replace(leadingArticle, '') : plainText
  return wantedText.replace(/['’]/g, '').replace(/\s+/g, ' ')
}
