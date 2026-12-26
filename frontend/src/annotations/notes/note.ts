import { ref } from 'vue'
import { sendRequest } from '../../server/request'
import type { Passage } from '../passages/text_range'

export type NotePassage = Passage & { inquiry_id: string }

export type Note = { id: string; content: string; passage: NotePassage | null }

export type PassageNote = Note & { passage: NotePassage }

export const subjectNotes = ref<Note[]>([])

let latestSubjectId: string | undefined

export async function reloadNotes(subjectId: string) {
  latestSubjectId = subjectId
  const notes = await sendRequest<Note[]>('GET', `/subjects/${subjectId}/notes`)
  if (subjectId === latestSubjectId) {
    subjectNotes.value = notes
  }
}

export function hasPassage(note: Note): note is PassageNote {
  return note.passage !== null
}

export function addNote(subjectId: string, content: string) {
  return sendRequest<void>('POST', `/subjects/${subjectId}/notes`, { content })
}

export function addPassageNote(inquiryId: string, passage: Passage, content: string) {
  return sendRequest<void>('POST', `/inquiries/${inquiryId}/notes`, { content, passage })
}

export function changeNote(noteId: string, content: string) {
  return sendRequest<void>('PUT', `/notes/${noteId}`, { content })
}

export function deleteNote(noteId: string) {
  return sendRequest<void>('DELETE', `/notes/${noteId}`)
}
