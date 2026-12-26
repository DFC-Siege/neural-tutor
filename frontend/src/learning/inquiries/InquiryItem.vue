<script setup lang="ts">
import { computed } from 'vue'
import { renderMarkdown } from './markdown'
import type { Inquiry, InquiryDepth } from '../subject'

const props = defineProps<{ inquiry: Inquiry; level: number; isSelected: boolean }>()
defineEmits<{ select: [] }>()

const deepestVisibleLevel = 4

const depthDescriptions: Record<InquiryDepth, string> = {
  goes_deeper: 'Goes deeper',
  definition: 'Foundation: definition',
  axiom: 'Foundation: axiom',
  empirical_fact: 'Foundation: observed fact',
  open_question: 'Foundation: open question',
}

const explanation = computed(() => renderMarkdown(props.inquiry.explanation))
const indentation = computed(() => `${Math.min(props.level, deepestVisibleLevel) * 0.9}rem`)
</script>

<template>
  <article class="inquiry" :class="{ selected: isSelected }" :style="{ marginLeft: indentation }">
    <h3>
      <button type="button" :aria-pressed="isSelected" @click="$emit('select')">
        {{ inquiry.question }}
      </button>
    </h3>
    <div class="explanation" v-html="explanation"></div>
    <small>{{ depthDescriptions[inquiry.depth] }} · from model knowledge, no sources</small>
  </article>
</template>

<style scoped>
.inquiry {
  padding: 0.25rem 0 0.75rem 0.9rem;
  border-left: 3px solid var(--border-color);
}

.inquiry.selected {
  border-left-color: var(--accent-color);
}

h3 {
  margin: 0;
  font-size: 1rem;
}

h3 button {
  min-height: 0;
  padding: 0.2rem 0;
  border: none;
  background: none;
  font-weight: 600;
  text-align: left;
}

.explanation {
  overflow-wrap: anywhere;
}

.explanation :deep(pre) {
  overflow-x: auto;
}
</style>
