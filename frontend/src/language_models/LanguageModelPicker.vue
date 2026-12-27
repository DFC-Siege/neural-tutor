<script setup lang="ts">
import { onMounted } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  describeModel,
  languageModels,
  reloadLanguageModels,
  selectLanguageModel,
} from './language_model_connection'

defineProps<{ isDisabled: boolean }>()

const { state, runAction } = useServerAction()

onMounted(() => runAction(reloadLanguageModels))

function changeSelection(event: Event) {
  if (event.target instanceof HTMLSelectElement) {
    const id = event.target.value
    return runAction(() => selectLanguageModel(id))
  }
}
</script>

<template>
  <div class="text-sm text-muted">
    <RouterLink
      v-if="languageModels?.connections.length === 0"
      class="text-link"
      :to="{ name: 'settings' }"
    >
      {{ translate('Connect a language model to begin') }}
    </RouterLink>
    <label v-else-if="languageModels" class="flex items-center gap-1">
      {{ translate('Answered by') }}
      <select
        class="min-w-0 cursor-pointer truncate bg-surface text-content"
        :value="languageModels.selected_id"
        :disabled="isDisabled"
        @change="changeSelection"
      >
        <option
          v-for="connection in languageModels.connections"
          :key="connection.id"
          :value="connection.id"
        >
          {{ describeModel(connection) }}
        </option>
      </select>
    </label>
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
  </div>
</template>
