<script setup lang="ts">
import { ref, watch } from 'vue'
import { translate } from '../../localization/translate'
import { findTaughtLanguages } from '../../practice/practice_card'
import { describeLanguage, guessLanguages } from '../../speech/language_guess'
import SpeakButton from '../../speech/SpeakButton.vue'

const props = defineProps<{
  subjectId: string
  selectedText: string
  lessonText: string
  isDisabled: boolean
}>()
defineEmits<{ highlight: []; writeNote: [] }>()

const languageCodes = ref<string[]>([])

watch(
  () => props.selectedText,
  async (selectedText) => {
    const taughtLanguages = findTaughtLanguages(props.subjectId)
    const guessedCodes = await guessLanguages(selectedText, props.lessonText, taughtLanguages)
    if (selectedText === props.selectedText) {
      languageCodes.value = guessedCodes
    }
  },
  { immediate: true },
)
</script>

<template>
  <div class="flex flex-wrap gap-1 text-sm select-none" @pointerdown.prevent>
    <button
      type="button"
      class="button shadow-lg"
      :disabled="isDisabled"
      @click="$emit('highlight')"
    >
      <span class="text-highlight" aria-hidden="true">★</span> {{ translate('Highlight') }}
    </button>
    <button
      type="button"
      class="button shadow-lg"
      :disabled="isDisabled"
      @click="$emit('writeNote')"
    >
      <span class="text-accent" aria-hidden="true">✎</span> {{ translate('Note') }}
    </button>
    <SpeakButton
      v-for="languageCode in languageCodes"
      :key="`${languageCode} ${selectedText}`"
      :text="selectedText"
      :language-code="languageCode"
      :label="languageCodes.length === 1 ? translate('Listen') : describeLanguage(languageCode)"
    />
  </div>
</template>
