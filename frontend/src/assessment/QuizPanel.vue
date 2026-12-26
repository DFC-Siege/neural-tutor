<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { masteryDescriptions } from '../knowledge_graph/mastery'
import { ReadableError } from '../server/request'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { mentionsJapanese } from '../user_interface/kana/kana'
import { renderMarkdown } from '../user_interface/markdown'
import { completeAnswer, createAnswerDraft, type AnswerDraft } from './questions/answer_draft'
import QuestionField from './questions/QuestionField.vue'
import { startQuiz, submitAnswers, type Quiz, type QuizResult, type Verdict } from './quiz'

const props = defineProps<{ subjectId: string; chapterId?: string }>()
const emit = defineEmits<{ completed: [difficultQuestions: string[]] }>()

type AnsweredQuiz = { quiz: Quiz; drafts: AnswerDraft[] }

type QuizProgress =
  | { status: 'not_started' }
  | { status: 'answering'; answeredQuiz: AnsweredQuiz }
  | { status: 'graded'; answeredQuiz: AnsweredQuiz; result: QuizResult }

const verdictTexts: Record<Verdict, string> = {
  correct: '✓ Correct',
  partly_correct: '~ Partly correct',
  incorrect: '✗ Not quite',
}

const { state, runAction, cancelAction } = useServerAction()
const progress = ref<QuizProgress>({ status: 'not_started' })

onBeforeUnmount(cancelAction)

function start() {
  return runAction(async (cancellation) => {
    const quiz = await startQuiz(props.subjectId, props.chapterId, cancellation)
    progress.value = {
      status: 'answering',
      answeredQuiz: { quiz, drafts: quiz.questions.map(createAnswerDraft) },
    }
  })
}

function completeAnswers({ drafts }: AnsweredQuiz) {
  return drafts.map((draft, index) => {
    const answer = completeAnswer(draft)
    if (answer === undefined) {
      throw new ReadableError(`Question ${index + 1} has no complete answer`)
    }
    return answer
  })
}

function submit(answeredQuiz: AnsweredQuiz) {
  return runAction(async (cancellation) => {
    const answers = completeAnswers(answeredQuiz)
    const result = await submitAnswers(answeredQuiz.quiz.id, answers, cancellation)
    progress.value = { status: 'graded', answeredQuiz, result }
    const difficultQuestions = answeredQuiz.quiz.questions.filter(
      (_, index) => result.grades[index]?.verdict !== 'correct',
    )
    emit(
      'completed',
      difficultQuestions.map(({ question }) => question),
    )
  })
}
</script>

<template>
  <section class="grid gap-6">
    <form
      v-if="progress.status !== 'not_started'"
      class="grid gap-8"
      @submit.prevent="submit(progress.answeredQuiz)"
    >
      <fieldset
        v-for="(question, index) in progress.answeredQuiz.quiz.questions"
        :key="index"
        class="grid gap-2"
        :disabled="progress.status === 'graded' || state.status === 'running'"
      >
        <legend class="mb-2 font-semibold">
          {{ index + 1 }}. <InlineMarkdown :text="question.question" />
        </legend>
        <QuestionField
          v-if="progress.answeredQuiz.drafts[index]"
          v-model="progress.answeredQuiz.drafts[index]"
          :question="question"
          :offers-kana="mentionsJapanese(JSON.stringify(progress.answeredQuiz.quiz.questions))"
        />
        <div v-if="progress.status === 'graded' && progress.result.grades[index]" role="status">
          <strong
            :class="progress.result.grades[index].verdict === 'incorrect' ? 'text-error' : 'text-accent'"
          >
            {{ verdictTexts[progress.result.grades[index].verdict] }}
          </strong>
          <div
            class="prose max-w-none prose-theme wrap-anywhere"
            v-html="renderMarkdown(progress.result.grades[index].feedback)"
          ></div>
        </div>
      </fieldset>
      <button
        v-if="progress.status === 'answering'"
        type="submit"
        class="primary-button justify-self-start"
        :disabled="state.status === 'running'"
      >
        Check my answers
      </button>
    </form>
    <p
      v-if="progress.status !== 'not_started' && progress.answeredQuiz.quiz.reference_tests.length > 0"
      class="text-sm text-muted"
    >
      Modelled on published tests:
      <template v-for="({ title, url }, index) in progress.answeredQuiz.quiz.reference_tests" :key="url">
        <template v-if="index > 0">, </template>
        <a class="text-link" :href="url" target="_blank" rel="noreferrer">{{ title }}</a>
      </template>
    </p>
    <p v-if="progress.status === 'graded' && progress.result.mastery" class="section-title">
      Your level: {{ masteryDescriptions[progress.result.mastery.level] }}
    </p>
    <ActionFeedback
      :state="state"
      :running-message="progress.status === 'answering' ? 'Checking…' : 'Writing your test…'"
      :cancel="cancelAction"
    />
    <button
      v-if="progress.status !== 'answering' && state.status !== 'running'"
      type="button"
      class="button justify-self-start"
      @click="start"
    >
      {{ progress.status === 'graded' ? 'Take another test' : 'Start a test' }}
    </button>
  </section>
</template>
