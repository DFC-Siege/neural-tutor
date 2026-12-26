<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { masteryDescriptions } from '../knowledge_graph/mastery'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  startQuiz,
  submitAnswers,
  type Quiz,
  type QuizAnswer,
  type QuizResult,
  type Verdict,
} from './quiz'

const props = defineProps<{ subjectId: string }>()
const emit = defineEmits<{ completed: [] }>()

type AnsweredQuiz = {
  quiz: Quiz
  selectedOptions: Record<number, number>
  openAnswers: Record<number, string>
}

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

onMounted(start)
onBeforeUnmount(cancelAction)

function start() {
  return runAction(async (cancellation) => {
    const quiz = await startQuiz(props.subjectId, cancellation)
    progress.value = {
      status: 'answering',
      answeredQuiz: { quiz, selectedOptions: {}, openAnswers: {} },
    }
  })
}

function buildAnswers({ quiz, selectedOptions, openAnswers }: AnsweredQuiz): QuizAnswer[] {
  return quiz.questions.map((question, index) => {
    if (question.kind === 'open') {
      return { kind: 'open', answer: openAnswers[index] ?? '' }
    }
    const selectedOption = selectedOptions[index]
    if (selectedOption === undefined) {
      throw new Error(`Question ${index + 1} has no answer`)
    }
    return { kind: 'multiple_choice', selected_option: selectedOption }
  })
}

function submit(answeredQuiz: AnsweredQuiz) {
  return runAction(async (cancellation) => {
    const answers = buildAnswers(answeredQuiz)
    const result = await submitAnswers(answeredQuiz.quiz.id, answers, cancellation)
    progress.value = { status: 'graded', answeredQuiz, result }
    emit('completed')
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
        <legend class="mb-2 font-semibold">{{ index + 1 }}. {{ question.question }}</legend>
        <template v-if="question.kind === 'multiple_choice'">
          <label
            v-for="(option, optionIndex) in question.options"
            :key="optionIndex"
            class="flex cursor-pointer items-center gap-3 rounded-control border border-border bg-surface px-control-x py-control-y has-checked:border-accent"
          >
            <input
              v-model="progress.answeredQuiz.selectedOptions[index]"
              type="radio"
              class="accent-accent"
              :name="`question-${index}`"
              :value="optionIndex"
              required
            />
            {{ option }}
          </label>
        </template>
        <textarea
          v-else
          v-model="progress.answeredQuiz.openAnswers[index]"
          class="text-field"
          rows="3"
          aria-label="Your answer"
          required
        ></textarea>
        <p v-if="progress.status === 'graded' && progress.result.grades[index]" role="status">
          <strong
            :class="progress.result.grades[index].verdict === 'incorrect' ? 'text-error' : 'text-accent'"
          >
            {{ verdictTexts[progress.result.grades[index].verdict] }}.
          </strong>
          {{ progress.result.grades[index].feedback }}
        </p>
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
    <p v-if="progress.status === 'graded'" class="section-title">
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
