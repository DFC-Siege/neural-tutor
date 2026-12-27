<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../../src/localization/translate'
import { useServerAction } from '../../src/server/server_action'
import ActionFeedback from '../../src/user_interface/ActionFeedback.vue'
import {
  allowSharedModel,
  refuseSharedModel,
  type ManagedSharedModel,
  type ManagedUser,
} from '../administration'

const props = defineProps<{
  user: ManagedUser
  model: ManagedSharedModel
  reload: () => Promise<void>
}>()

const { state, runAction } = useServerAction()
const access = computed(() =>
  props.user.shared_models.find(({ shared_model_id }) => shared_model_id === props.model.id),
)

function toggleAccess() {
  return runAction(async () => {
    await (access.value
      ? refuseSharedModel(props.user.id, props.model.id)
      : allowSharedModel(props.user.id, props.model.id, null))
    await props.reload()
  })
}

function saveLimit(event: Event) {
  if (event.target instanceof HTMLInputElement && event.target.reportValidity()) {
    const limit = event.target.value === '' ? null : event.target.valueAsNumber
    return runAction(async () => {
      await allowSharedModel(props.user.id, props.model.id, limit)
      await props.reload()
    })
  }
}
</script>

<template>
  <li class="grid gap-2">
    <label class="flex cursor-pointer items-center gap-3">
      <input
        type="checkbox"
        class="accent-accent"
        :checked="access !== undefined"
        :disabled="state.status === 'running'"
        @click.prevent="toggleAccess"
      />
      {{ model.name ?? model.connection.model_name }}
    </label>
    <label v-if="access" class="ml-7 flex flex-wrap items-center gap-2 text-sm text-muted">
      {{ translate('{count} used this month, limit:', { count: access.used_request_count }) }}
      <input
        type="number"
        class="text-field w-28 text-content"
        min="1"
        max="1000000"
        :value="access.monthly_request_limit"
        :placeholder="String(model.monthly_request_limit)"
        :disabled="state.status === 'running'"
        @change="saveLimit"
      />
    </label>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </li>
</template>
