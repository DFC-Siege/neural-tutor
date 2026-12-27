import type { LessonExercise } from '../../exercises/lesson_exercise'
import type { Citation } from '../../sources/source'
import type { LessonTool } from '../../tools/lesson_tool'

export const WHY_QUESTION = 'Why is that?'

export type InquiryDepth =
  | 'goes_deeper'
  | 'definition'
  | 'axiom'
  | 'empirical_fact'
  | 'open_question'

export type Inquiry = {
  id: string
  parent_inquiry_id: string | null
  chapter_id: string | null
  question: string
  explanation: string
  depth: InquiryDepth
  citations: Citation[]
  exercises: LessonExercise[]
  tools: LessonTool[]
}
