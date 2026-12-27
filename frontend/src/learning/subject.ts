import { encodeImages, type QuestionImage } from '../media/question_images'
import { sendRequest } from '../server/request'
import type { Inquiry } from './inquiries/inquiry'
import type { ToolKind } from '../tools/lesson_tool'
import type { LearningPlan } from './plan/learning_plan'

export type SubjectDetails = {
  id: string
  title: string
  summary: string
  plan: LearningPlan | null
  useful_tools: ToolKind[]
  inquiries: Inquiry[]
}

export function loadSubject(subjectId: string) {
  return sendRequest<SubjectDetails>('GET', `/subjects/${subjectId}`)
}

export function introduceSubject(
  title: string,
  images: QuestionImage[],
  cancellation: AbortSignal,
) {
  return sendRequest<{ subject_id: string; new_inquiry_id: string | null }>(
    'POST',
    '/subjects',
    { title, images: encodeImages(images) },
    cancellation,
  )
}

export function askAboutSubject(
  subjectId: string,
  question: string,
  images: QuestionImage[],
  parentInquiryId: string | null,
  cancellation: AbortSignal,
) {
  const inquiry = { question, images: encodeImages(images), parent_inquiry_id: parentInquiryId }
  const path = `/subjects/${subjectId}/inquiries`
  return sendRequest<{ inquiry_id: string }>('POST', path, inquiry, cancellation)
}

export function deleteSubject(subjectId: string) {
  return sendRequest<void>('DELETE', `/subjects/${subjectId}`)
}
