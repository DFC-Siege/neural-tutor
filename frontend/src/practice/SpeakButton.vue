<script setup lang="ts">
import { ref } from 'vue'
import { speak } from './speech'

const props = defineProps<{ text: string; languageCode: string }>()
const problem = ref('')

let latestRequest = 0

function dismissProblem() {
  latestRequest += 1
  problem.value = ''
}

async function listen() {
  dismissProblem()
  const request = latestRequest
  const outcome = await speak(props.text, props.languageCode)
  if (outcome.status === 'failed' && request === latestRequest) {
    problem.value = outcome.message
  }
}
</script>

<template>
  <span>
    <button
      type="button"
      class="icon-button"
      aria-label="Listen"
      title="Listen"
      @click="listen"
      @blur="dismissProblem"
    >
      ▶
    </button>
    <span
      v-if="problem"
      role="alert"
      class="fixed inset-x-4 bottom-4 z-10 mx-auto max-w-form rounded-control border border-border bg-surface p-3 text-left text-sm font-normal shadow-lg"
    >
      {{ problem }}
    </span>
  </span>
</template>
