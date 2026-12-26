import { sendRequest } from '../server/request'

export type InquiryDepth =
  | 'goes_deeper'
  | 'definition'
  | 'axiom'
  | 'empirical_fact'
  | 'open_question'

export type Inquiry = {
  id: string
  parent_inquiry_id: string | null
  question: string
  explanation: string
  depth: InquiryDepth
}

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
