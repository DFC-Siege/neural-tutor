<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { masteryDescriptions } from '../knowledge_graph/knowledge_overview'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  startQuiz,
  submitAnswers,
  type Quiz,
  type QuizAnswer,
  type QuizQuestion,
  type QuizResult,
  type Verdict,
} from './quiz'

const props = defineProps<{ subjectId: string }>()
const emit = defineEmits<{ completed: [] }>()

type QuizProgress =
  | { status: 'not_started' }
  | { status: 'answering'; quiz: Quiz }
  | { status: 'graded'; quiz: Quiz; result: QuizResult }

const verdictTexts: Record<Verdict, string> = {
  correct: '✓ Correct',
  partly_correct: '~ Partly correct',
  incorrect: '✗ Not quite',
}

const { state, runAction, cancelAction } = useServerAction()
const progress = ref<QuizProgress>({ status: 'not_started' })
const selectedOptions = ref<Record<number, number>>({})
const openAnswers = ref<Record<number, string>>({})

onMounted(start)
onBeforeUnmount(cancelAction)

function start() {
  return runAction(async (cancellation) => {
    const quiz = await startQuiz(props.subjectId, cancellation)
    selectedOptions.value = {}
    openAnswers.value = {}
    progress.value = { status: 'answering', quiz }
  })
}

function buildAnswer(question: QuizQuestion, index: number): QuizAnswer {
  return question.kind === 'multiple_choice'
    ? { kind: 'multiple_choice', selected_option: selectedOptions.value[index] ?? 0 }
    : { kind: 'open', answer: openAnswers.value[index] ?? '' }
}

function submit(quiz: Quiz) {
  return runAction(async (cancellation) => {
    const result = await submitAnswers(quiz.id, quiz.questions.map(buildAnswer), cancellation)
    progress.value = { status: 'graded', quiz, result }
    emit('completed')
  })
}
</script>

<template>
  <section class="grid gap-6">
    <form
      v-if="progress.status !== 'not_started'"
      class="grid gap-8"
      @submit.prevent="submit(progress.quiz)"
    >
      <fieldset
        v-for="(question, index) in progress.quiz.questions"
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
              v-model="selectedOptions[index]"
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
          v-model="openAnswers[index]"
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
