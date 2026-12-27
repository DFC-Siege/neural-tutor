<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { translate, type TranslationKey } from '../../localization/translate'
import AnnotatedText from '../../annotations/lesson_text/AnnotatedText.vue'
import LessonExerciseList from '../../exercises/LessonExerciseList.vue'
import CorrectionDetails from '../../lesson_review/CorrectionDetails.vue'
import { isQuestionImage, type MediaItem } from '../../media/media'
import CitationList from '../../sources/CitationList.vue'
import LessonToolList from '../../tools/LessonToolList.vue'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'
import { renderMarkdown } from '../../user_interface/markdown'
import { describeQuestion, type Inquiry, type InquiryDepth } from './inquiry'

const props = defineProps<{
  subjectId: string
  inquiry: Inquiry
  earlierInquiry: Inquiry | undefined
  isOpen: boolean
  isSelected: boolean
  media: MediaItem[]
}>()
defineEmits<{ select: []; showEarlier: [inquiryId: string] }>()

const depthDescriptions: Record<InquiryDepth, TranslationKey> = {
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

const questionImages = computed(() => props.media.filter(isQuestionImage))
const explanation = computed(() => renderMarkdown(props.inquiry.explanation))
</script>

<template>
  <article
    :id="inquiry.id"
    class="scroll-mt-4 border-l-3 pl-4"
    :class="[isSelected ? 'border-accent' : 'border-border', isOpen ? 'pb-6' : 'pb-2']"
  >
    <button
      v-if="earlierInquiry"
      type="button"
      class="text-link block max-w-full truncate text-left text-sm"
      @click="$emit('showEarlier', earlierInquiry.id)"
    >
      {{ translate('Follows from:') }}
      <InlineMarkdown :text="describeQuestion(earlierInquiry.question)" />
    </button>
    <h2>
      <button
        type="button"
        class="cursor-pointer py-1 text-left font-semibold wrap-anywhere"
        :class="inquiry.parent_inquiry_id === null ? 'text-2xl' : 'text-lg'"
        :title="isOpen ? translate('Continue from this answer') : translate('Open this answer')"
        :aria-expanded="isOpen"
        @click="$emit('select')"
      >
        <span aria-hidden="true" class="mr-2 text-sm text-muted">{{ isOpen ? '▾' : '▸' }}</span>
        <InlineMarkdown class="whitespace-pre-line" :text="describeQuestion(inquiry.question)" />
      </button>
    </h2>
    <div v-if="hasBeenOpened" v-show="isOpen">
      <div v-if="questionImages.length > 0" class="my-3 flex flex-wrap gap-2">
        <a
          v-for="{ id } in questionImages"
          :key="id"
          :href="`/api/media/${id}/image`"
          target="_blank"
          rel="noopener"
        >
          <img
            :src="`/api/media/${id}/image`"
            :alt="translate('Image with this question')"
            class="max-h-48 rounded-control object-contain"
          />
        </a>
      </div>
      <AnnotatedText :subject-id="subjectId" :inquiry-id="inquiry.id" :html="explanation" />
      <CorrectionDetails :inquiry-id="inquiry.id" />
      <LessonToolList :tools="inquiry.tools" />
      <slot name="tools"></slot>
      <LessonExerciseList :exercises="inquiry.exercises" />
      <CitationList :citations="inquiry.citations" />
      <small class="text-muted">
        {{ translate(depthDescriptions[inquiry.depth]) }}
        <template v-if="inquiry.citations.length === 0">{{
          translate('· from the model, without sources')
        }}</template>
      </small>
      <slot></slot>
    </div>
  </article>
</template>
