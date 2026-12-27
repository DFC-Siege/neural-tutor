<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  describeModel,
  languageModels,
  selectModelFor,
  type IdentifiedConnection,
  type ModelPurpose,
} from './language_model_connection'

const props = defineProps<{
  purpose: ModelPurpose
  label: string
  emptyLabel: string
  isSuitable: (connection: IdentifiedConnection) => boolean
}>()

const { state, runAction } = useServerAction()
const suitableConnections = computed(
  () => languageModels.value?.connections.filter(props.isSuitable) ?? [],
)

function changeSelection(event: Event) {
  if (event.target instanceof HTMLSelectElement) {
    const { value } = event.target
    return runAction(() => selectModelFor(props.purpose, value === '' ? null : value))
  }
}
</script>

<template>
  <div class="grid max-w-form gap-3">
    <label class="field-label">
      {{ label }}
      <select
        class="text-field"
        :value="languageModels?.[`${purpose}_id`] ?? ''"
        :disabled="state.status === 'running'"
        @change="changeSelection"
      >
        <option value="">{{ emptyLabel }}</option>
        <option
          v-for="connection in suitableConnections"
          :key="connection.id"
          :value="connection.id"
        >
          {{ describeModel(connection) }}
        </option>
      </select>
    </label>
    <small class="text-muted"><slot></slot></small>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </div>
</template>
