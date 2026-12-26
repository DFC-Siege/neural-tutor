import { sendRequest } from '../server/request'

export type Note = { id: string; content: string }

export function loadNotes(subjectId: string) {
  return sendRequest<Note[]>('GET', `/subjects/${subjectId}/notes`)
}

export function addNote(subjectId: string, content: string) {
  return sendRequest<void>('POST', `/subjects/${subjectId}/notes`, { content })
}

export function changeNote(noteId: string, content: string) {
  return sendRequest<void>('PUT', `/notes/${noteId}`, { content })
}

export function deleteNote(noteId: string) {
  return sendRequest<void>('DELETE', `/notes/${noteId}`)
}
