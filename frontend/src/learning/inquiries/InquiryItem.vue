<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import AnnotatedText from '../../annotations/lesson_text/AnnotatedText.vue'
import LessonExerciseList from '../../exercises/LessonExerciseList.vue'
import CorrectionDetails from '../../lesson_review/CorrectionDetails.vue'
import CitationList from '../../sources/CitationList.vue'
import LessonToolList from '../../tools/LessonToolList.vue'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'
import { renderMarkdown } from '../../user_interface/markdown'
import type { Inquiry, InquiryDepth } from './inquiry'

const props = defineProps<{
  subjectId: string
  inquiry: Inquiry
  level: number
  isOpen: boolean
  isSelected: boolean
}>()
defineEmits<{ select: [] }>()

const deepestVisibleLevel = 4

const depthDescriptions: Record<InquiryDepth, string> = {
  goes_deeper: 'Goes deeper',
  definition: 'Foundation: definition',
  axiom: 'Foundation: axiom',
  empirical_fact: 'Foundation: observed fact',
  open_question: 'Foundation: open question',
}

const hasBeenOpened = ref(props.isOpen)

watch(
  () => props.isOpen,
  () => (hasBeenOpened.value = true),
)

const explanation = computed(() => renderMarkdown(props.inquiry.explanation))
const indentation = computed(() => {
  const visibleLevel = Math.min(props.level, deepestVisibleLevel)
  return `calc(var(--spacing-inquiry-indentation) * ${visibleLevel})`
})
</script>

<template>
  <article
    :id="inquiry.id"
    class="scroll-mt-4 border-l-3 pl-4"
    :class="[isSelected ? 'border-accent' : 'border-border', isOpen ? 'pb-6' : 'pb-2']"
    :style="{ marginLeft: indentation }"
  >
    <h2>
      <button
        type="button"
        class="cursor-pointer py-1 text-left font-semibold wrap-anywhere"
        :class="level === 0 ? 'text-2xl' : 'text-lg'"
        :title="isOpen ? 'Continue from this answer' : 'Open this answer'"
        :aria-expanded="isOpen"
        @click="$emit('select')"
      >
        <span aria-hidden="true" class="mr-2 text-sm text-muted">{{ isOpen ? '▾' : '▸' }}</span>
        <InlineMarkdown class="whitespace-pre-line" :text="inquiry.question" />
      </button>
    </h2>
    <div v-if="hasBeenOpened" v-show="isOpen">
      <AnnotatedText :subject-id="subjectId" :inquiry-id="inquiry.id" :html="explanation" />
      <CorrectionDetails :inquiry-id="inquiry.id" />
      <LessonToolList :tools="inquiry.tools" />
      <LessonExerciseList :exercises="inquiry.exercises" />
      <CitationList :citations="inquiry.citations" />
      <small class="text-muted">
        {{ depthDescriptions[inquiry.depth] }}
        <template v-if="inquiry.citations.length === 0">· from the model, without sources</template>
      </small>
      <slot></slot>
    </div>
  </article>
</template>
