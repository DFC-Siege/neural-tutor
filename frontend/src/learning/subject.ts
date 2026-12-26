import { sendRequest } from '../server/request'
import type { Inquiry } from './inquiries/inquiry'

export type SubjectDetails = {
  id: string
  title: string
  summary: string
  inquiries: Inquiry[]
}

export function loadSubject(subjectId: string) {
  return sendRequest<SubjectDetails>('GET', `/subjects/${subjectId}`)
}

export function introduceSubject(title: string) {
  return sendRequest<{ subject_id: string }>('POST', '/subjects', { title })
}

export function askAboutSubject(
  subjectId: string,
  question: string,
  parentInquiryId: string | null,
) {
  return sendRequest<{ inquiry_id: string }>('POST', `/subjects/${subjectId}/inquiries`, {
    question,
    parent_inquiry_id: parentInquiryId,
  })
}

export function deleteSubject(subjectId: string) {
  return sendRequest<void>('DELETE', `/subjects/${subjectId}`)
}
