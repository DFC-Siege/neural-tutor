<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { translate } from '../localization/translate'
import {
  completeAnswer,
  createAnswerDraft,
  restoreAnswerDraft,
  type AnswerDraft,
} from '../exercises/answer_draft'
import ExerciseField from '../exercises/ExerciseField.vue'
import { masteryDescriptions } from '../knowledge_graph/mastery'
import { ReadableError } from '../server/request'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { mentionsJapanese } from '../user_interface/kana/kana'
import { useAnswerSaving } from './answer_saving'
import CompletedQuizList from './CompletedQuizList.vue'
import {
  loadQuizOverview,
  startQuiz,
  submitAnswers,
  type CompletedQuiz,
  type Quiz,
  type QuizResult,
} from './quiz'
import QuizQuestion from './QuizQuestion.vue'

const props = defineProps<{ subjectId: string; chapterId?: string }>()
const emit = defineEmits<{ completed: [difficultQuestions: string[]] }>()

type AnsweredQuiz = { quiz: Quiz; drafts: AnswerDraft[] }

type QuizProgress =
  | { status: 'not_started' }
  | { status: 'answering'; answeredQuiz: AnsweredQuiz }
  | { status: 'graded'; answeredQuiz: AnsweredQuiz; result: QuizResult }

const { state, runAction, cancelAction } = useServerAction()
const { state: loadingState, runAction: runLoading } = useServerAction()
const { saveSoon, saveNow, discardUnsavedAnswers } = useAnswerSaving()
const progress = ref<QuizProgress>({ status: 'not_started' })
const completedQuizzes = ref<CompletedQuiz[]>([])

onMounted(() =>
  runLoading(async () => {
    const { unfinished, completed } = await loadQuizOverview(props.subjectId, props.chapterId)
    completedQuizzes.value = completed
    if (unfinished !== null) {
      showQuiz(unfinished)
    }
  }),
)

function showQuiz(quiz: Quiz) {
  const drafts = quiz.questions.map((question, index) => {
    const answer = quiz.answers?.[index]
    return answer ? restoreAnswerDraft(answer) : createAnswerDraft(question)
  })
  progress.value = { status: 'answering', answeredQuiz: { quiz, drafts } }
}

function start() {
  return runAction(async (cancellation) => {
    showQuiz(await startQuiz(props.subjectId, props.chapterId, cancellation))
    const { completed } = await loadQuizOverview(props.subjectId, props.chapterId)
    completedQuizzes.value = completed
  })
}

watch(
  () => (progress.value.status === 'answering' ? progress.value.answeredQuiz : undefined),
  (answeredQuiz, previousQuiz) => {
    if (answeredQuiz !== undefined && answeredQuiz === previousQuiz) {
      saveSoon(answeredQuiz.quiz.id, answeredQuiz.drafts)
    }
  },
  { deep: true },
)

function completeAnswers({ drafts }: AnsweredQuiz) {
  return drafts.map((draft, index) => {
    const answer = completeAnswer(draft)
    if (answer === undefined) {
      throw new ReadableError(
        translate('Question {number} has no complete answer', { number: index + 1 }),
      )
    }
    return answer
  })
}

function submit(answeredQuiz: AnsweredQuiz) {
  return runAction(async (cancellation) => {
    const answers = completeAnswers(answeredQuiz)
    saveNow()
    const result = await submitAnswers(answeredQuiz.quiz.id, answers, cancellation)
    discardUnsavedAnswers()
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
      <QuizQuestion
        v-for="(question, index) in progress.answeredQuiz.quiz.questions"
        :key="index"
        :number="index + 1"
        :question="question"
        :grade="progress.status === 'graded' ? progress.result.grades[index] : undefined"
        :is-disabled="progress.status === 'graded' || state.status === 'running'"
      >
        <ExerciseField
          v-if="progress.answeredQuiz.drafts[index]"
          v-model="progress.answeredQuiz.drafts[index]"
          :exercise="question"
          :offers-kana="mentionsJapanese(JSON.stringify(progress.answeredQuiz.quiz.questions))"
        />
      </QuizQuestion>
      <button
        v-if="progress.status === 'answering'"
        type="submit"
        class="primary-button justify-self-start"
        :disabled="state.status === 'running'"
      >
        {{ translate('Check my answers') }}
      </button>
    </form>
    <p
      v-if="
        progress.status !== 'not_started' && progress.answeredQuiz.quiz.reference_tests.length > 0
      "
      class="text-sm text-muted"
    >
      {{ translate('Modelled on published tests:') }}
      <template
        v-for="({ title, url }, index) in progress.answeredQuiz.quiz.reference_tests"
        :key="url"
      >
        <template v-if="index > 0">, </template>
        <a class="text-link" :href="url" target="_blank" rel="noreferrer">{{ title }}</a>
      </template>
    </p>
    <p v-if="progress.status === 'graded' && progress.result.mastery" class="section-title">
      {{
        translate('Your level: {level}', {
          level: translate(masteryDescriptions[progress.result.mastery.level]),
        })
      }}
    </p>
    <ActionFeedback
      :state="state"
      :running-message="
        progress.status === 'answering' ? translate('Checking…') : translate('Writing your test…')
      "
      :cancel="cancelAction"
    />
    <ActionFeedback :state="loadingState" :running-message="translate('One moment…')" />
    <button
      v-if="
        progress.status !== 'answering' &&
        loadingState.status !== 'running' &&
        state.status !== 'running'
      "
      type="button"
      class="button justify-self-start"
      @click="start"
    >
      {{
        progress.status === 'graded' ? translate('Take another test') : translate('Start a test')
      }}
    </button>
    <CompletedQuizList v-if="completedQuizzes.length > 0" :quizzes="completedQuizzes" />
  </section>
</template>
