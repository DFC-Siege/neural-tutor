import { toKana } from 'wanakana'

export type WritingScript = 'latin' | 'hiragana' | 'katakana'

type KanaScript = Exclude<WritingScript, 'latin'>

const conversionModes = { hiragana: 'toHiragana', katakana: 'toKatakana' } as const
const finalN = { hiragana: 'ん', katakana: 'ン' } as const

export function writeInScript(text: string, script: WritingScript): string {
  if (script === 'latin') {
    return text
  }
  const lastWord = text.match(/[んン]?[a-z'-]+$/i)?.[0]
  if (lastWord !== undefined) {
    return text.slice(0, -lastWord.length) + convertWord(lastWord, script)
  }
  return finishWriting(text.slice(0, -1), script) + convertWord(text.slice(-1), script)
}

export function finishWriting(text: string, script: WritingScript): string {
  if (script === 'latin') {
    return text
  }
  return text
    .replace(/([んン])n(?![a-z'])/gi, '$1')
    .replace(/(?<=^|[\u3040-\u30ff])n(?![a-z'])/gi, finalN[script])
}

function convertWord(word: string, script: KanaScript) {
  const wordWithSeparatedN = word.replace(/([んン]n)n/gi, '$1').replace(/nn/gi, "n'n")
  return toKana(wordWithSeparatedN, { IMEMode: conversionModes[script] })
}

export function mentionsJapanese(text: string): boolean {
  return /[\u3040-\u30ff]|hiragana|katakana|jap[ao]n/i.test(text)
}
