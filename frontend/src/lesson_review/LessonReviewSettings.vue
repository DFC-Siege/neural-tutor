<script setup lang="ts">
import ModelPurposeSelect from '../language_models/ModelPurposeSelect.vue'
</script>

<template>
  <ModelPurposeSelect
    purpose="lesson_review"
    label="Check lessons with"
    empty-label="Do not check lessons"
    :is-suitable="() => true"
  >
    This model looks for mistakes in the background and corrects them. It checks the text of every
    lesson once, including the lessons you already have. You get a message when something changed. A
    stronger model than the one that teaches finds the most.
  </ModelPurposeSelect>
</template>
