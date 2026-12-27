<script setup lang="ts">
import { renderMarkdown } from '../user_interface/markdown'
import type { Grade, Verdict } from './exercise'

defineProps<{ grade: Grade }>()

const verdictTexts: Record<Verdict, string> = {
  correct: '✓ Correct',
  partly_correct: '~ Partly correct',
  incorrect: '✗ Not quite',
}
</script>

<template>
  <div role="status">
    <strong :class="grade.verdict === 'incorrect' ? 'text-error' : 'text-accent'">
      {{ verdictTexts[grade.verdict] }}
    </strong>
    <div
      class="prose max-w-none prose-theme wrap-anywhere"
      v-html="renderMarkdown(grade.feedback)"
    ></div>
  </div>
</template>
