<script setup lang="ts">
import { computed } from 'vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { languageModels, selectWebSearch } from './language_model_connection'

const { state, runAction } = useServerAction()
const searchableConnections = computed(
  () => languageModels.value?.connections.filter(({ provider }) => provider !== 'ollama') ?? [],
)

function changeSelection(event: Event) {
  if (event.target instanceof HTMLSelectElement) {
    const { value } = event.target
    return runAction(() => selectWebSearch(value === '' ? null : value))
  }
}
</script>

<template>
  <div class="grid max-w-form gap-3">
    <label class="field-label">
      Search the web with
      <select
        class="text-field"
        :value="languageModels?.web_search_id ?? ''"
        :disabled="state.status === 'running'"
        @change="changeSelection"
      >
        <option value="">No model, only Wikipedia</option>
        <option v-for="{ id, model_name } in searchableConnections" :key="id" :value="id">
          {{ model_name }}
        </option>
      </select>
    </label>
    <small class="text-muted">
      This model looks for good pages on new subjects and for published tests. Claude Code and
      Anthropic can search. For OpenAI compatible services, pick a model with web search.
    </small>
    <ActionFeedback :state="state" running-message="One moment…" />
  </div>
</template>
