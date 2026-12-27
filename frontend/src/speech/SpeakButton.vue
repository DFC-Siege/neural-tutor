<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { translate } from '../localization/translate'
import { speak, stopSpeaking } from './speech'

const props = defineProps<{ text: string; languageCode: string; label?: string }>()

const isSpeaking = ref(false)
const problem = ref('')
let latestRequest = 0

onBeforeUnmount(stop)

function stop() {
  latestRequest += 1
  problem.value = ''
  if (isSpeaking.value) {
    isSpeaking.value = false
    stopSpeaking()
  }
}

async function toggle() {
  const wasSpeaking = isSpeaking.value
  stop()
  if (wasSpeaking) {
    return
  }
  const request = latestRequest
  isSpeaking.value = true
  const outcome = await speak(props.text, props.languageCode)
  if (request === latestRequest) {
    isSpeaking.value = false
    problem.value = outcome.status === 'failed' ? outcome.message : ''
  }
}
</script>

<template>
  <span>
    <button
      type="button"
      :class="label ? 'button shadow-lg' : 'icon-button'"
      :aria-label="isSpeaking ? translate('Stop') : (label ?? translate('Listen'))"
      :title="isSpeaking ? translate('Stop') : (label ?? translate('Listen'))"
      @click="toggle"
      @blur="problem = ''"
    >
      <span aria-hidden="true">{{ isSpeaking ? '■' : '▶' }}</span> {{ label }}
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
