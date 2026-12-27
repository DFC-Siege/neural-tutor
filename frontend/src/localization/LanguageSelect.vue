<script setup lang="ts">
import { findSupportedLanguage } from './language'
import { languageNames, translate, type LanguageCode } from './translate'

const props = defineProps<{ language: LanguageCode | null; isDisabled: boolean }>()
const emit = defineEmits<{ choose: [language: LanguageCode | null] }>()

function changeLanguage(event: Event) {
  if (event.target instanceof HTMLSelectElement) {
    emit('choose', findSupportedLanguage([event.target.value]) ?? null)
    event.target.value = props.language ?? ''
  }
}
</script>

<template>
  <label class="field-label">
    {{ translate('Language') }}
    <select
      class="text-field"
      :value="language ?? ''"
      :disabled="isDisabled"
      @change="changeLanguage"
    >
      <option value="">{{ translate('Automatic') }}</option>
      <option v-for="(name, code) in languageNames" :key="code" :value="code" :lang="code">
        {{ name }}
      </option>
    </select>
  </label>
</template>
