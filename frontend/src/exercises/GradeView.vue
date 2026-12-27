<script setup lang="ts">
import { translate, type TranslationKey } from '../localization/translate'
import { renderMarkdown } from '../user_interface/markdown'
import type { Grade, Verdict } from './exercise'

defineProps<{ grade: Grade }>()

const verdictTexts: Record<Verdict, TranslationKey> = {
  correct: '✓ Correct',
  partly_correct: '~ Partly correct',
  incorrect: '✗ Not quite',
}
</script>

<template>
  <div role="status">
    <strong :class="grade.verdict === 'incorrect' ? 'text-error' : 'text-accent'">
      {{ translate(verdictTexts[grade.verdict]) }}
    </strong>
    <div
      class="prose max-w-none prose-theme wrap-anywhere"
      v-html="renderMarkdown(grade.feedback)"
    ></div>
  </div>
</template>
