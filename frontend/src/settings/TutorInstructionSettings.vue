<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  loadTutorInstructions,
  resetTutorInstructions,
  saveTutorInstructions,
} from './tutor_instructions'

const { state, runAction } = useServerAction()
const instructions = ref('')
const savedInstructions = ref<string>()

onMounted(() => runAction(showSavedInstructions))

async function showSavedInstructions() {
  const loadedInstructions = (await loadTutorInstructions()).instructions
  savedInstructions.value = loadedInstructions
  instructions.value = loadedInstructions
}

function save() {
  return runAction(async () => {
    await saveTutorInstructions(instructions.value)
    await showSavedInstructions()
  })
}

function confirmReset() {
  if (window.confirm(translate('Replace your instructions with the default ones?'))) {
    return runAction(async () => {
      await resetTutorInstructions()
      await showSavedInstructions()
    })
  }
}
</script>

<template>
  <form class="grid gap-3" @submit.prevent="save">
    <fieldset
      v-if="savedInstructions !== undefined"
      class="grid gap-3"
      :disabled="state.status === 'running'"
    >
      <textarea
        v-model="instructions"
        class="text-field font-mono text-sm"
        rows="14"
        maxlength="20000"
        :aria-label="translate('Tutor instructions')"
        required
      ></textarea>
      <div class="flex flex-wrap gap-2">
        <button type="submit" class="primary-button" :disabled="instructions === savedInstructions">
          {{ translate('Save') }}
        </button>
        <button type="button" class="button" @click="confirmReset">
          {{ translate('Reset to default') }}
        </button>
      </div>
    </fieldset>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </form>
</template>
