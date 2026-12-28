<script setup lang="ts">
import { computed, nextTick, onMounted, ref, useTemplateRef } from 'vue'
import { translate } from '../localization/translate'
import SpeakButton from '../speech/SpeakButton.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { useKeyboardShortcuts } from '../user_interface/keyboard_shortcuts'
import { findSpokenFront, type PracticeCard, type Recall } from './practice_card'
import type { PracticeWay } from './practice_choice'
import { isTypedAnswerCorrect } from './typed_answer'

const props = defineProps<{ card: PracticeCard; way: PracticeWay; isSaving: boolean }>()
const emit = defineEmits<{ answered: [recall: Recall] }>()

const isAnswerVisible = ref(false)
const typedAnswer = ref('')
const answerField = useTemplateRef<HTMLInputElement>('answerField')
const answerButtons = useTemplateRef<HTMLElement>('answerButtons')
const isFrontVisible = computed(() => props.way !== 'recall' || isAnswerVisible.value)
const suggestion = computed<Recall>(() =>
  props.way === 'type' && !isTypedAnswerCorrect(props.card, typedAnswer.value)
    ? 'forgotten'
    : 'remembered',
)

onMounted(() => answerField.value?.focus({ preventScroll: true }))
useKeyboardShortcuts({
  ' ': showAnswer,
  '1': () => answer('forgotten'),
  '2': () => answer('remembered'),
})

async function showAnswer() {
  isAnswerVisible.value = true
  if (props.way === 'type') {
    await nextTick()
    answerButtons.value?.querySelector<HTMLElement>('.primary-button')?.focus()
  }
}

function answer(recall: Recall) {
  if (isAnswerVisible.value && !props.isSaving) {
    emit('answered', recall)
  }
}
</script>

<template>
  <div class="grid justify-items-center gap-4">
    <div v-if="isFrontVisible" class="flex items-center gap-2">
      <span class="text-3xl font-bold wrap-anywhere" :lang="card.language_code ?? undefined">
        <InlineMarkdown :text="card.front" />
      </span>
      <SpeakButton
        v-if="card.language_code && (way !== 'type' || isAnswerVisible)"
        :text="findSpokenFront(card)"
        :language-code="card.language_code"
      />
    </div>
    <p v-if="way === 'recall' || isAnswerVisible" class="text-xl">
      <InlineMarkdown :text="card.back" />
    </p>
    <template v-if="isAnswerVisible">
      <p v-if="way === 'type'" role="status">
        {{ typedAnswer }}
        <strong :class="suggestion === 'remembered' ? 'text-accent' : 'text-error'">
          {{ suggestion === 'remembered' ? translate('✓ Correct') : translate('✗ Not quite') }}
        </strong>
      </p>
      <p v-if="card.pronunciation" class="text-muted">{{ card.pronunciation }}</p>
      <p v-if="card.example">
        <span :lang="card.language_code ?? undefined">{{ card.example }}</span>
        <SpeakButton
          v-if="card.language_code"
          :text="card.example"
          :language-code="card.language_code"
        />
        <br />
        <span class="text-muted">{{ card.example_translation }}</span>
      </p>
      <div ref="answerButtons" class="flex gap-2">
        <button
          type="button"
          :class="suggestion === 'forgotten' ? 'primary-button' : 'button'"
          :title="translate('Shortcut: 1')"
          @click="answer('forgotten')"
        >
          {{ translate('I forgot') }}
        </button>
        <button
          type="button"
          :class="suggestion === 'remembered' ? 'primary-button' : 'button'"
          :title="translate('Shortcut: 2')"
          @click="answer('remembered')"
        >
          {{ translate('I knew it') }}
        </button>
      </div>
    </template>
    <form v-else-if="way === 'type'" class="flex gap-2" @submit.prevent="showAnswer">
      <input
        ref="answerField"
        v-model="typedAnswer"
        class="text-field min-w-0"
        :aria-label="translate('Your answer')"
        autocapitalize="off"
        autocomplete="off"
        spellcheck="false"
      />
      <button type="submit" class="primary-button">{{ translate('Check') }}</button>
    </form>
    <button
      v-else
      type="button"
      class="primary-button"
      :title="translate('Shortcut: Space')"
      @click="showAnswer"
    >
      {{ translate('Show the answer') }}
    </button>
  </div>
</template>
