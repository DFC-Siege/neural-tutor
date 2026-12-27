import { translate } from '../localization/translate'
import type { SpeechOutcome } from './speech_outcome'

const VOICE_LOADING_TIME_IN_MILLISECONDS = 1000

export async function speakWithBrowser(
  text: string,
  languageCode: string,
  cancellation: AbortSignal,
): Promise<SpeechOutcome> {
  if (!('speechSynthesis' in window)) {
    return { status: 'failed', message: translate('This browser cannot read text aloud.') }
  }
  const voice = findVoice(await loadVoices(), languageCode)
  if (voice === undefined) {
    return { status: 'failed', message: describeMissingVoice(languageCode) }
  }
  if (cancellation.aborted) {
    return { status: 'spoken' }
  }
  const utterance = new SpeechSynthesisUtterance(text)
  utterance.voice = voice
  utterance.lang = voice.lang
  return new Promise((resolve) => {
    utterance.onend = () => resolve({ status: 'spoken' })
    utterance.onerror = ({ error }) =>
      resolve(
        error === 'canceled' || error === 'interrupted'
          ? { status: 'spoken' }
          : {
              status: 'failed',
              message: translate('The voice of this computer could not read this aloud.'),
            },
      )
    window.speechSynthesis.speak(utterance)
  })
}

export function findVoice<Voice extends { lang: string }>(
  voices: Voice[],
  languageCode: string,
): Voice | undefined {
  const wantedCode = normalizeCode(languageCode)
  return (
    voices.find(({ lang }) => normalizeCode(lang) === wantedCode) ??
    voices.find(({ lang }) => findLanguage(lang) === findLanguage(languageCode))
  )
}

function normalizeCode(languageCode: string) {
  return languageCode.replace('_', '-').toLowerCase()
}

function findLanguage(languageCode: string) {
  return normalizeCode(languageCode).split('-')[0]
}

function loadVoices(): Promise<SpeechSynthesisVoice[]> {
  const voices = window.speechSynthesis.getVoices()
  if (voices.length > 0) {
    return Promise.resolve(voices)
  }
  return new Promise((resolve) => {
    const finish = () => resolve(window.speechSynthesis.getVoices())
    window.speechSynthesis.addEventListener('voiceschanged', finish, { once: true })
    setTimeout(finish, VOICE_LOADING_TIME_IN_MILLISECONDS)
  })
}

function describeMissingVoice(languageCode: string) {
  return translate(
    'Your browser found no voice for this language ({language}). Install one on your computer and restart the browser. On Linux, install speech-dispatcher and espeak-ng.',
    { language: languageCode },
  )
}
