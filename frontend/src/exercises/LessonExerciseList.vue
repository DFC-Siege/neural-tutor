<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import { mentionsJapanese } from '../user_interface/kana/kana'
import type { LessonExercise } from './lesson_exercise'
import LessonExerciseForm from './LessonExerciseForm.vue'

const props = defineProps<{ exercises: LessonExercise[] }>()

const offersKana = computed(() =>
  mentionsJapanese(JSON.stringify(props.exercises.map(({ exercise }) => exercise))),
)
</script>

<template>
  <section
    v-if="exercises.length > 0"
    class="my-6 grid gap-6 rounded-control border border-border p-4"
    :aria-label="translate('Your turn')"
  >
    <h3 class="section-title">{{ translate('Your turn') }}</h3>
    <LessonExerciseForm
      v-for="lessonExercise in exercises"
      :key="lessonExercise.id + JSON.stringify(lessonExercise.exercise)"
      :lesson-exercise="lessonExercise"
      :offers-kana="offersKana"
    />
  </section>
</template>
