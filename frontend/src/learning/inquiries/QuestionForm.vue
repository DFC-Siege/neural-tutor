<script setup lang="ts">
import { ref, useTemplateRef } from 'vue'
import LanguageModelPicker from '../../language_models/LanguageModelPicker.vue'
import type { ActionOutcome } from '../../server/server_action'
import { WHY_QUESTION } from './inquiry'

const props = defineProps<{
  isDisabled: boolean
  askQuestion: (question: string) => Promise<ActionOutcome>
}>()

const question = ref('')
const input = useTemplateRef('input')

async function submit() {
  if ((await props.askQuestion(question.value)) === 'succeeded') {
    question.value = ''
  }
}

defineExpose({ focus: () => input.value?.focus() })
</script>

<template>
  <form class="grid gap-2" @submit.prevent="submit">
    <div class="flex min-w-0 gap-2">
      <button
        type="button"
        class="button whitespace-nowrap"
        title="Ask why about the selected answer. Shortcut: W"
        :disabled="isDisabled"
        @click="askQuestion(WHY_QUESTION)"
      >
        But why?
      </button>
      <input
        ref="input"
        v-model="question"
        class="text-field min-w-0 flex-1"
        aria-label="Your question"
        placeholder="Ask your own question"
        title="Shortcut: Q"
        maxlength="2000"
        required
        :disabled="isDisabled"
        @keydown.esc="input?.blur()"
      />
      <button type="submit" class="primary-button" :disabled="isDisabled">Ask</button>
    </div>
    <LanguageModelPicker :is-disabled="isDisabled" />
  </form>
</template>
