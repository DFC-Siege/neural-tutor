<script setup lang="ts">
import { translate } from '../localization/translate'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import KanaTextField from '../user_interface/kana/KanaTextField.vue'
import type { AnswerDraft } from './answer_draft'
import type { Exercise } from './exercise'
import MatchingField from './fields/MatchingField.vue'
import MultipleChoiceField from './fields/MultipleChoiceField.vue'
import OrderingField from './fields/OrderingField.vue'

defineProps<{ exercise: Exercise; offersKana: boolean }>()
const draft = defineModel<AnswerDraft>({ required: true })
</script>

<template>
  <MultipleChoiceField
    v-if="exercise.kind === 'multiple_choice' && draft.kind === 'multiple_choice'"
    v-model="draft.selectedOption"
    :options="exercise.options"
  />
  <MatchingField
    v-else-if="exercise.kind === 'matching' && draft.kind === 'matching'"
    v-model="draft.matches"
    :items="exercise.items"
    :matches="exercise.matches"
  />
  <OrderingField v-else-if="draft.kind === 'ordering'" v-model="draft.items" />
  <label
    v-else-if="exercise.kind === 'calculation' && draft.kind === 'calculation'"
    class="flex items-center gap-3"
  >
    <input
      v-model="draft.value"
      class="text-field w-40"
      inputmode="decimal"
      :aria-label="translate('Your answer')"
      autocomplete="off"
      required
    />
    <InlineMarkdown :text="exercise.unit" />
  </label>
  <KanaTextField
    v-else-if="offersKana && (draft.kind === 'short_answer' || draft.kind === 'open')"
    v-model="draft.answer"
    :element="draft.kind === 'open' ? 'textarea' : 'input'"
    :aria-label="translate('Your answer')"
    autocomplete="off"
    required
  />
  <input
    v-else-if="draft.kind === 'short_answer'"
    v-model="draft.answer"
    class="text-field"
    :aria-label="translate('Your answer')"
    autocomplete="off"
    required
  />
  <textarea
    v-else-if="draft.kind === 'open'"
    v-model="draft.answer"
    class="text-field"
    rows="3"
    :aria-label="translate('Your answer')"
    required
  ></textarea>
</template>
