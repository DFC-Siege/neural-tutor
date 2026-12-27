<script setup lang="ts">
import { ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  cancelChange,
  removeTool,
  requestChange,
  restoreTool,
  type ToolAvailability,
} from './custom_tool'

const props = defineProps<{
  toolId: string
  tool: ToolAvailability
  canBeRestored: boolean
  reloadTools: () => Promise<void>
}>()

const { state, runAction } = useServerAction()
const isDescribingChange = ref(false)
const changeRequest = ref('')

function changeWith(action: (toolId: string) => Promise<void>) {
  return runAction(async () => {
    await action(props.toolId)
    await props.reloadTools()
  })
}

async function submitChange() {
  const outcome = await changeWith((toolId) => requestChange(toolId, changeRequest.value))
  if (outcome === 'succeeded') {
    changeRequest.value = ''
    isDescribingChange.value = false
  }
}

function confirmRemoval() {
  if (window.confirm(translate('Remove this tool? It also disappears from your lessons.'))) {
    return changeWith(removeTool)
  }
}
</script>

<template>
  <div class="grid gap-2">
    <div class="flex flex-wrap gap-2 text-sm">
      <template v-if="tool.status === 'usable'">
        <button
          type="button"
          class="icon-button"
          :aria-expanded="isDescribingChange"
          @click="isDescribingChange = !isDescribingChange"
        >
          {{ translate('Change') }}
        </button>
        <button
          v-if="canBeRestored"
          type="button"
          class="icon-button"
          @click="changeWith(restoreTool)"
        >
          {{ translate('Undo last change') }}
        </button>
      </template>
      <button
        v-if="tool.status === 'changing'"
        type="button"
        class="icon-button"
        @click="changeWith(cancelChange)"
      >
        {{ translate('Cancel change') }}
      </button>
      <button type="button" class="icon-button" @click="confirmRemoval">
        {{ translate('Remove') }}
      </button>
    </div>
    <form
      v-if="isDescribingChange && tool.status === 'usable'"
      class="grid gap-2"
      @submit.prevent="submitChange"
    >
      <label class="field-label">
        {{ translate('What should be different?') }}
        <textarea
          v-model="changeRequest"
          class="text-field"
          rows="2"
          maxlength="2000"
          required
        ></textarea>
      </label>
      <button
        type="submit"
        class="primary-button justify-self-start"
        :disabled="state.status === 'running'"
      >
        {{ translate('Change this tool') }}
      </button>
    </form>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </div>
</template>
