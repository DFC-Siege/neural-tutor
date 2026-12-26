import { sendRequest } from '../server/request'
import { readLocale } from './locale'
import { splitText } from './text_parts'

type SpokenLanguages =
  | { status: 'none' }
  | { status: 'some'; language_codes: string[] }
  | { status: 'all' }

let spokenLanguages: Promise<SpokenLanguages> | undefined

export async function canServerSpeak(languageCode: string): Promise<boolean> {
  spokenLanguages ??= sendRequest<SpokenLanguages>('GET', '/spoken-languages')
  try {
    const languages = await spokenLanguages
    return (
      languages.status === 'all' ||
      (languages.status === 'some' &&
        languages.language_codes.includes(readLocale(languageCode)?.language ?? ''))
    )
  } catch {
    spokenLanguages = undefined
    return false
  }
}

export async function playFromServer(
  text: string,
  languageCode: string,
  cancellation: AbortSignal,
) {
  const parts = splitText(text)
  let nextRecording = loadRecording(parts[0], languageCode)
  for (const index of parts.keys()) {
    const recording = nextRecording
    nextRecording = loadRecording(parts[index + 1], languageCode)
    if (recording !== undefined) {
      await playRecording(recording, cancellation)
    }
    if (cancellation.aborted) {
      nextRecording?.removeAttribute('src')
      nextRecording?.load()
      return
    }
  }
}

function loadRecording(text: string | undefined, languageCode: string) {
  if (text === undefined) {
    return undefined
  }
  const request = new URLSearchParams({ text, language_code: languageCode })
  const recording = new Audio(`/api/speech?${request}`)
  recording.preload = 'auto'
  return recording
}

function playRecording(recording: HTMLAudioElement, cancellation: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    if (cancellation.aborted) {
      return resolve()
    }
    const stop = () => {
      resolve()
      recording.pause()
    }
    cancellation.addEventListener('abort', stop, { once: true })
    recording.addEventListener('ended', () => resolve())
    recording.addEventListener('error', () => reject(recording.error))
    recording.play().catch(reject)
  })
}
