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
  <form class="question-form" @submit.prevent="submit">
    <button type="button" :disabled="isDisabled" @click="askQuestion(WHY_QUESTION)">
      Why? <kbd>w</kbd>
    </button>
    <input
      ref="input"
      v-model="question"
      aria-label="Your question"
      placeholder="Ask something else (q)"
      maxlength="2000"
      required
      :readonly="isDisabled"
      @keydown.esc="input?.blur()"
    />
    <button type="submit" :disabled="isDisabled">Ask</button>
  </form>
</template>

<style scoped>
.question-form {
  display: flex;
  gap: 0.5rem;
}

input {
  flex: 1;
  min-width: 0;
}
</style>
