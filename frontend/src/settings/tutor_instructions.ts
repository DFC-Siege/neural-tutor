import { sendRequest } from '../server/request'

export type TutorInstructions = { instructions: string }

export function loadTutorInstructions() {
  return sendRequest<TutorInstructions>('GET', '/tutor-instructions')
}

export function saveTutorInstructions(instructions: string) {
  return sendRequest<void>('PUT', '/tutor-instructions', { instructions })
}

export function resetTutorInstructions() {
  return sendRequest<void>('DELETE', '/tutor-instructions')
}
