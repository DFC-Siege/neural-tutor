import { sendRequest } from '../server/request'
import type { Inquiry } from './inquiries/inquiry'
import type { LearningPlan } from './plan/learning_plan'

export type SubjectDetails = {
  id: string
  title: string
  summary: string
  plan: LearningPlan | null
  inquiries: Inquiry[]
}

export function loadSubject(subjectId: string) {
  return sendRequest<SubjectDetails>('GET', `/subjects/${subjectId}`)
}

export function introduceSubject(title: string, cancellation: AbortSignal) {
  return sendRequest<{ subject_id: string }>('POST', '/subjects', { title }, cancellation)
}

export function askAboutSubject(
  subjectId: string,
  question: string,
  parentInquiryId: string | null,
  cancellation: AbortSignal,
) {
  const inquiry = { question, parent_inquiry_id: parentInquiryId }
  const path = `/subjects/${subjectId}/inquiries`
  return sendRequest<{ inquiry_id: string }>('POST', path, inquiry, cancellation)
}

export function deleteSubject(subjectId: string) {
  return sendRequest<void>('DELETE', `/subjects/${subjectId}`)
}
