<script setup lang="ts">
import { restoreAnswerDraft } from '../exercises/answer_draft'
import ExerciseField from '../exercises/ExerciseField.vue'
import { formatDate, translate } from '../localization/translate'
import type { CompletedQuiz } from './quiz'
import QuizQuestion from './QuizQuestion.vue'

defineProps<{ quizzes: CompletedQuiz[] }>()

function countCorrect({ grades }: CompletedQuiz) {
  return grades.filter(({ verdict }) => verdict === 'correct').length
}
</script>

<template>
  <section class="grid gap-3">
    <h3 class="font-semibold">{{ translate('Previous tests') }}</h3>
    <details
      v-for="quiz in quizzes"
      :key="quiz.id"
      class="rounded-control border border-border px-control-x py-control-y"
    >
      <summary class="cursor-pointer">
        {{ formatDate(quiz.completed_at) }} ·
        {{
          translate('{correct} of {total} correct', {
            correct: countCorrect(quiz),
            total: quiz.questions.length,
          })
        }}
      </summary>
      <div class="mt-4 grid gap-8">
        <p v-if="quiz.answers === null" class="text-sm text-muted">
          {{ translate('Your answers to this test were not saved.') }}
        </p>
        <QuizQuestion
          v-for="(question, index) in quiz.questions"
          :key="index"
          :number="index + 1"
          :question="question"
          :grade="quiz.grades[index]"
          is-disabled
        >
          <ExerciseField
            v-if="quiz.answers?.[index]"
            :model-value="restoreAnswerDraft(quiz.answers[index])"
            :exercise="question"
            :offers-kana="false"
          />
        </QuizQuestion>
      </div>
    </details>
  </section>
</template>
