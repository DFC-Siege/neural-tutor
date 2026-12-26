<script setup lang="ts">
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'
import KanaTextField from '../../user_interface/kana/KanaTextField.vue'
import type { QuizQuestion } from '../quiz'
import type { AnswerDraft } from './answer_draft'
import MatchingField from './MatchingField.vue'
import MultipleChoiceField from './MultipleChoiceField.vue'
import OrderingField from './OrderingField.vue'

defineProps<{ question: QuizQuestion; offersKana: boolean }>()
const draft = defineModel<AnswerDraft>({ required: true })
</script>

<template>
  <MultipleChoiceField
    v-if="question.kind === 'multiple_choice' && draft.kind === 'multiple_choice'"
    v-model="draft.selectedOption"
    :options="question.options"
  />
  <MatchingField
    v-else-if="question.kind === 'matching' && draft.kind === 'matching'"
    v-model="draft.matches"
    :items="question.items"
    :matches="question.matches"
  />
  <OrderingField v-else-if="draft.kind === 'ordering'" v-model="draft.items" />
  <label
    v-else-if="question.kind === 'calculation' && draft.kind === 'calculation'"
    class="flex items-center gap-3"
  >
    <input
      v-model="draft.value"
      class="text-field w-40"
      inputmode="decimal"
      aria-label="Your answer"
      autocomplete="off"
      required
    />
    <InlineMarkdown :text="question.unit" />
  </label>
  <KanaTextField
    v-else-if="offersKana && (draft.kind === 'short_answer' || draft.kind === 'open')"
    v-model="draft.answer"
    :element="draft.kind === 'open' ? 'textarea' : 'input'"
    aria-label="Your answer"
    autocomplete="off"
    required
  />
  <input
    v-else-if="draft.kind === 'short_answer'"
    v-model="draft.answer"
    class="text-field"
    aria-label="Your answer"
    autocomplete="off"
    required
  />
  <textarea
    v-else-if="draft.kind === 'open'"
    v-model="draft.answer"
    class="text-field"
    rows="3"
    aria-label="Your answer"
    required
  ></textarea>
</template>
