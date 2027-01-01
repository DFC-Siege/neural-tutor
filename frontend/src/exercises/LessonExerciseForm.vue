<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue'
import { translate } from '../localization/translate'
import { ReadableError } from '../server/request'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { completeAnswer, createAnswerDraft, restoreAnswerDraft } from './answer_draft'
import type { Grade } from './exercise'
import ExerciseField from './ExerciseField.vue'
import GradeView from './GradeView.vue'
import { checkAnswer, findLatestAttempt, type LessonExercise } from './lesson_exercise'

const props = defineProps<{ lessonExercise: LessonExercise; offersKana: boolean }>()

const { exercise } = props.lessonExercise
const latestAttempt = findLatestAttempt(props.lessonExercise)
const { state, runAction, cancelAction } = useServerAction()
const draft = ref(
  latestAttempt === null ? createAnswerDraft(exercise) : restoreAnswerDraft(latestAttempt.answer),
)
const grade = ref<Grade | undefined>(latestAttempt?.grade)

onBeforeUnmount(cancelAction)
watch(draft, forgetGrade, { deep: true, flush: 'sync' })
watch(
  () => props.lessonExercise,
  (reloadedExercise) => {
    if (findLatestAttempt(reloadedExercise) === null) {
      forgetGrade()
    }
  },
)

function forgetGrade() {
  cancelAction()
  grade.value = undefined
}

function check() {
  return runAction(async (cancellation) => {
    const answer = completeAnswer(draft.value)
    if (answer === undefined) {
      throw new ReadableError(translate('Complete your answer first'))
    }
    grade.value = undefined
    grade.value = await checkAnswer(props.lessonExercise.id, answer, cancellation)
  })
}
</script>

<template>
  <form class="grid gap-3" @submit.prevent="check">
    <fieldset class="grid gap-2">
      <legend class="mb-2 font-semibold"><InlineMarkdown :text="exercise.question" /></legend>
      <ExerciseField v-model="draft" :exercise="exercise" :offers-kana="offersKana" />
    </fieldset>
    <GradeView v-if="grade" :grade="grade" />
    <button
      v-if="grade?.verdict !== 'correct' && state.status !== 'running'"
      type="submit"
      class="button justify-self-start"
    >
      {{ grade ? translate('Check again') : translate('Check') }}
    </button>
    <ActionFeedback
      :state="state"
      :running-message="translate('Checking…')"
      :cancel="cancelAction"
    />
  </form>
</template>
