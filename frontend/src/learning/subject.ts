import { encodeAttachments, type QuestionAttachment } from '../media/attachments/attachment'
import { sendRequest } from '../server/request'
import type { Inquiry, NewLesson } from './inquiries/inquiry'
import type { ToolKind } from '../tools/lesson_tool'
import type { LearningPlan } from './plan/learning_plan'
import type { SubjectSuggestion } from './subject_suggestion'

export type SubjectDetails = {
  id: string
  title: string
  summary: string
  plan: LearningPlan | null
  useful_tools: ToolKind[]
  inquiries: Inquiry[]
  suggestions: SubjectSuggestion[]
}

type IntroducedSubject = {
  subject_id: string
  new_lesson: (NewLesson & { inquiry_id: string }) | null
}

export function loadSubject(subjectId: string) {
  return sendRequest<SubjectDetails>('GET', `/subjects/${subjectId}`)
}

type IntroductionApproach = 'open_known_lessons' | 'teach_separately'

export function introduceSubject(
  title: string,
  approach: IntroductionApproach,
  attachments: QuestionAttachment[],
  cancellation: AbortSignal,
) {
  const request = { title, approach, ...encodeAttachments(attachments) }
  return sendRequest<IntroducedSubject>('POST', '/subjects', request, cancellation)
}

export function askAboutSubject(
  subjectId: string,
  question: string,
  attachments: QuestionAttachment[],
  parentInquiryId: string | null,
  cancellation: AbortSignal,
) {
  const inquiry = {
    question,
    ...encodeAttachments(attachments),
    parent_inquiry_id: parentInquiryId,
  }
  const path = `/subjects/${subjectId}/inquiries`
  return sendRequest<{ inquiry_id: string }>('POST', path, inquiry, cancellation)
}

export function deleteSubject(subjectId: string) {
  return sendRequest<void>('DELETE', `/subjects/${subjectId}`)
}
