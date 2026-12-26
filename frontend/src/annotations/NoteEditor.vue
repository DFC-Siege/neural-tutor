<script setup lang="ts">
import { ref } from 'vue'
import type { ActionOutcome } from '../server/server_action'

const props = defineProps<{
  initialContent: string
  isDisabled: boolean
  save: (content: string) => Promise<ActionOutcome>
  cancel?: () => void
}>()

const content = ref(props.initialContent)

async function submit() {
  if ((await props.save(content.value)) === 'succeeded') {
    content.value = ''
  }
}
</script>

<template>
  <form class="grid gap-2" @submit.prevent="submit">
    <textarea
      v-model="content"
      class="text-field"
      rows="5"
      maxlength="20000"
      placeholder="Write a note. Markdown works."
      aria-label="Note"
      required
      :disabled="isDisabled"
    ></textarea>
    <div class="flex gap-2">
      <button type="submit" class="primary-button" :disabled="isDisabled">Save note</button>
      <button v-if="cancel" type="button" class="button" :disabled="isDisabled" @click="cancel">
        Cancel
      </button>
    </div>
  </form>
</template>
