<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  loadTutorInstructions,
  resetTutorInstructions,
  saveTutorInstructions,
} from './tutor_instructions'

const { state, runAction } = useServerAction()
const instructions = ref('')
const savedInstructions = ref('')

onMounted(() => runAction(showSavedInstructions))

async function showSavedInstructions() {
  savedInstructions.value = (await loadTutorInstructions()).instructions
  instructions.value = savedInstructions.value
}

function save() {
  return runAction(async () => {
    await saveTutorInstructions(instructions.value)
    await showSavedInstructions()
  })
}

function confirmReset() {
  if (window.confirm('Replace your instructions with the default ones?')) {
    return runAction(async () => {
      await resetTutorInstructions()
      await showSavedInstructions()
    })
  }
}
</script>

<template>
  <form class="grid gap-3" @submit.prevent="save">
    <textarea
      v-model="instructions"
      class="text-field font-mono text-sm"
      rows="14"
      maxlength="20000"
      aria-label="Tutor instructions"
      required
    ></textarea>
    <div class="flex flex-wrap items-center gap-2">
      <button type="submit" class="primary-button" :disabled="instructions === savedInstructions">
        Save
      </button>
      <button type="button" class="button" @click="confirmReset">Reset to default</button>
      <ActionFeedback :state="state" running-message="One moment…" />
    </div>
  </form>
</template>
