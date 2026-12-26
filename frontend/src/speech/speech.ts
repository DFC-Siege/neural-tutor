import { speakWithBrowser } from './browser_voice'
import { canServerSpeak, playFromServer } from './server_voice'
import type { SpeechOutcome } from './speech_outcome'

let currentPlayback = new AbortController()

export function stopSpeaking() {
  currentPlayback.abort()
  window.speechSynthesis?.cancel()
}

export async function speak(text: string, languageCode: string): Promise<SpeechOutcome> {
  stopSpeaking()
  const playback = new AbortController()
  currentPlayback = playback
  if (await canServerSpeak(languageCode)) {
    try {
      await playFromServer(text, languageCode, playback.signal)
      return { status: 'spoken' }
    } catch (error) {
      console.warn('The voice engine failed, so the browser reads this aloud', error)
    }
  }
  return speakWithBrowser(text, languageCode, playback.signal)
}
