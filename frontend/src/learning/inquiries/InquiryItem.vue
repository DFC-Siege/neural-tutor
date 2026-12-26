<script setup lang="ts">
import { computed } from 'vue'
import BookmarkButton from '../../annotations/BookmarkButton.vue'
import { bookmarkedInquiryIds } from '../../annotations/bookmark'
import CitationList from '../../sources/CitationList.vue'
import { renderMarkdown } from '../../user_interface/markdown'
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
const indentation = computed(() => {
  const visibleLevel = Math.min(props.level, deepestVisibleLevel)
  return `calc(var(--spacing-inquiry-indentation) * ${visibleLevel})`
})
const borderColor = computed(() => {
  if (props.isSelected) {
    return 'border-accent'
  }
  return bookmarkedInquiryIds.value.has(props.inquiry.id) ? 'border-highlight' : 'border-border'
})
</script>

<template>
  <article
    :id="inquiry.id"
    class="scroll-mt-4 border-l-3 pb-6 pl-4"
    :class="borderColor"
    :style="{ marginLeft: indentation }"
  >
    <div class="flex items-start justify-between gap-2">
      <h2>
        <button
          type="button"
          class="cursor-pointer py-1 text-left text-lg font-semibold"
          title="Continue from this answer"
          :aria-pressed="isSelected"
          @click="$emit('select')"
        >
          {{ inquiry.question }}
        </button>
      </h2>
      <BookmarkButton :inquiry-id="inquiry.id" />
    </div>
    <div
      class="prose max-w-none prose-theme wrap-anywhere prose-pre:rounded-control prose-code:before:content-none prose-code:after:content-none"
      v-html="explanation"
    ></div>
    <CitationList :citations="inquiry.citations" />
    <small class="text-muted">
      {{ depthDescriptions[inquiry.depth] }}
      <template v-if="inquiry.citations.length === 0">· from the model, without sources</template>
    </small>
    <slot></slot>
  </article>
</template>
