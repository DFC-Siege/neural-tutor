<script setup lang="ts">
import { translate } from '../localization/translate'
import ModelPurposeSelect from '../language_models/ModelPurposeSelect.vue'
</script>

<template>
  <ModelPurposeSelect
    purpose="lesson_review"
    :label="translate('Check lessons with')"
    :empty-label="translate('Do not check lessons')"
    :is-suitable="() => true"
  >
    {{
      translate(
        'This model looks for mistakes in the background and corrects them. It checks every lesson once, with its cards and exercises, including the lessons you already have. You get a message when something changed. A stronger model than the one that teaches finds the most.',
      )
    }}
  </ModelPurposeSelect>
</template>
