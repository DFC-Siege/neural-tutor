<script setup lang="ts">
import { computed } from 'vue'
import { renderMarkdown } from './markdown'
import type { Inquiry, InquiryDepth } from './inquiry'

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
const indentation = computed(() => `calc(var(--spacing-inquiry-indentation) * ${Math.min(props.level, deepestVisibleLevel)})`)
</script>

<template>
  <article
    class="border-l-3 pt-1 pb-3 pl-3.5"
    :class="isSelected ? 'border-accent' : 'border-border'"
    :style="{ marginLeft: indentation }"
  >
    <h3>
      <button
        type="button"
        class="cursor-pointer py-1 text-left font-semibold"
        :aria-pressed="isSelected"
        @click="$emit('select')"
      >
        {{ inquiry.question }}
      </button>
    </h3>
    <div 
      class="prose max-w-none prose-theme wrap-anywhere prose-pre:rounded-control prose-code:before:content-none prose-code:after:content-none"
      v-html="explanation"
    ></div>
    <small class="text-muted">
      {{ depthDescriptions[inquiry.depth] }} · from model knowledge, no sources
    </small>
  </article>
</template>
