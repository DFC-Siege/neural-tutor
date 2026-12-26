<script setup lang="ts">
import { ref, useTemplateRef } from 'vue'
import type { ActionOutcome } from '../../server/server_action'
import { WHY_QUESTION } from './inquiry'

const props = defineProps<{
  isDisabled: boolean
  askQuestion: (question: string) => Promise<ActionOutcome>
}>()

const question = ref('')
const input = useTemplateRef('input')

async function submit() {
  input.value?.blur()
  if ((await props.askQuestion(question.value)) === 'succeeded') {
    question.value = ''
  }
}

defineExpose({ focus: () => input.value?.focus() })
</script>

<template>
  <form class="flex gap-2" @submit.prevent="submit">
    <button type="button" class="button" :disabled="isDisabled" @click="askQuestion(WHY_QUESTION)">
      Why? <kbd>w</kbd>
    </button>
    <input
      ref="input"
      v-model="question"
      class="text-field flex-1"
      aria-label="Your question"
      placeholder="Ask something else (q)"
      maxlength="2000"
      required
      :readonly="isDisabled"
      @keydown.esc="input?.blur()"
    />
    <button type="submit" class="primary-button" :disabled="isDisabled">Ask</button>
  </form>
</template>
