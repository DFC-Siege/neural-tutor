import type { LessonExercise } from '../../exercises/lesson_exercise'
import type { Citation } from '../../sources/source'
import { translate } from '../../localization/translate'
import type { LessonTool } from '../../tools/lesson_tool'

const INTRODUCTION_QUESTION = 'Where do I start?'
export const WHY_QUESTION = 'Why is that?'

export type InquiryDepth =
  'goes_deeper' | 'definition' | 'axiom' | 'empirical_fact' | 'open_question'

export type NewLesson = { video_would_help: boolean }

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

export function describeQuestion(question: string): string {
  return question === INTRODUCTION_QUESTION ? translate(INTRODUCTION_QUESTION) : question
}
