<script setup lang="ts">
import type { Exercise, Grade } from '../exercises/exercise'
import GradeView from '../exercises/GradeView.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'

defineProps<{
  number: number
  question: Exercise
  grade: Grade | undefined
  isDisabled: boolean
}>()
</script>

<template>
  <fieldset class="grid gap-2" :disabled="isDisabled">
    <legend class="mb-2 font-semibold">
      {{ number }}. <InlineMarkdown :text="question.question" />
    </legend>
    <slot></slot>
    <GradeView v-if="grade" :grade="grade" />
  </fieldset>
</template>
