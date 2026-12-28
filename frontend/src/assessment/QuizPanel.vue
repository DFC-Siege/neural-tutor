<script setup lang="ts">
import { onBeforeUnmount, onMounted, watch } from 'vue'
import ExerciseField from '../exercises/ExerciseField.vue'
import { masteryDescriptions } from '../knowledge_graph/mastery'
import { translate } from '../localization/translate'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { mentionsJapanese } from '../user_interface/kana/kana'
import CompletedQuizList from './CompletedQuizList.vue'
import { describeQuizzesPath } from './quiz'
import { openQuizSession } from './quiz_session'
import QuizQuestion from './QuizQuestion.vue'

const props = defineProps<{ subjectId: string; chapterId?: string }>()
const emit = defineEmits<{ completed: [difficultQuestions: string[]] }>()

const {
  state,
  loadingState,
  progress,
  completedQuizzes,
  answerSaving,
  start,
  submit,
  cancelAction,
  saveBeforeLeaving,
} = openQuizSession(describeQuizzesPath(props.subjectId, props.chapterId))

onMounted(() => window.addEventListener('pagehide', saveBeforeLeaving))
onBeforeUnmount(() => {
  window.removeEventListener('pagehide', saveBeforeLeaving)
  saveBeforeLeaving()
})

watch(
  () => (progress.value.status === 'answering' ? progress.value.answeredQuiz : undefined),
  (answeredQuiz, previousQuiz) => {
    if (answeredQuiz !== undefined && answeredQuiz === previousQuiz) {
      answerSaving.value?.schedule()
    }
  },
  { deep: true },
)

watch(progress, (newProgress) => {
  if (newProgress.status === 'graded') {
    const { answeredQuiz, result } = newProgress
    const difficultQuestions = answeredQuiz.quiz.questions.filter(
      (_, index) => result.grades[index]?.verdict !== 'correct',
    )
    emit(
      'completed',
      difficultQuestions.map(({ question }) => question),
    )
  }
})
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
    <p v-if="answerSaving?.problem.value" class="text-error" role="alert">
      {{ answerSaving.problem.value }}
    </p>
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
