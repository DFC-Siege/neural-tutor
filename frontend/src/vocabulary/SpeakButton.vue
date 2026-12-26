<script setup lang="ts">
import { speak } from './word'

defineProps<{ text: string; languageCode: string }>()
</script>

<template>
  <button
    type="button"
    class="icon-button"
    aria-label="Listen"
    title="Listen"
    @click="speak(text, languageCode)"
  >
    ▶
  </button>
</template>
