<script setup lang="ts">
import { ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { makeTool } from './custom_tool'

const props = defineProps<{ reloadTools: () => Promise<void> }>()

const { state, runAction } = useServerAction()
const isOpen = ref(false)
const purpose = ref('')

function submit() {
  return runAction(async () => {
    await makeTool(purpose.value)
    purpose.value = ''
    isOpen.value = false
    await props.reloadTools()
  })
}
</script>

<template>
  <div class="grid gap-2">
    <button
      v-if="!isOpen"
      type="button"
      class="primary-button justify-self-start"
      @click="isOpen = true"
    >
      {{ translate('Make a tool') }}
    </button>
    <form v-else class="grid max-w-form gap-2" @submit.prevent="submit">
      <label class="field-label">
        {{ translate('What should the tool do?') }}
        <textarea
          v-model="purpose"
          class="text-field"
          rows="4"
          maxlength="2000"
          required
          :placeholder="
            translate('For example: a row counter for a knitted hat that remembers where I was')
          "
          :disabled="state.status === 'running'"
        ></textarea>
      </label>
      <div class="flex gap-2">
        <button type="submit" class="primary-button" :disabled="state.status === 'running'">
          {{ translate('Make this tool') }}
        </button>
        <button
          type="button"
          class="button"
          :disabled="state.status === 'running'"
          @click="isOpen = false"
        >
          {{ translate('Close') }}
        </button>
      </div>
    </form>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </div>
</template>
