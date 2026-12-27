<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  deleteLanguageModel,
  languageModels,
  providerNames,
  reloadLanguageModels,
  selectLanguageModel,
  type IdentifiedConnection,
} from './language_model_connection'
import LanguageModelForm from './LanguageModelForm.vue'

type FormState =
  | { status: 'closed' }
  | { status: 'adding' }
  | { status: 'editing'; connection: IdentifiedConnection }

const { state, runAction } = useServerAction()
const formState = ref<FormState>({ status: 'closed' })
const editedConnection = computed(() =>
  formState.value.status === 'editing' ? formState.value.connection : null,
)

onMounted(() => runAction(reloadLanguageModels))

function confirmDeletion({ id, model_name }: IdentifiedConnection) {
  if (window.confirm(translate('Remove {name}?', { name: model_name }))) {
    formState.value = { status: 'closed' }
    return runAction(() => deleteLanguageModel(id))
  }
}
</script>

<template>
  <div class="grid gap-4">
    <ul class="grid gap-2">
      <li
        v-for="connection in languageModels?.connections"
        :key="connection.id"
        class="flex flex-wrap items-center gap-3 rounded-control border border-border bg-surface px-control-x py-control-y"
      >
        <label class="flex flex-1 cursor-pointer items-center gap-3">
          <input
            type="radio"
            name="selected_language_model"
            class="accent-accent"
            :checked="connection.id === languageModels?.selected_id"
            @click.prevent="runAction(() => selectLanguageModel(connection.id))"
          />
          <span class="grid">
            {{ connection.model_name }}
            <small class="text-muted">{{ translate(providerNames[connection.provider]) }}</small>
          </span>
        </label>
        <button
          type="button"
          class="icon-button"
          @click="formState = { status: 'editing', connection }"
        >
          {{ translate('Edit') }}
        </button>
        <button type="button" class="icon-button" @click="confirmDeletion(connection)">
          {{ translate('Remove') }}
        </button>
      </li>
    </ul>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    <button
      v-if="formState.status === 'closed'"
      type="button"
      class="button justify-self-start"
      @click="formState = { status: 'adding' }"
    >
      {{ translate('Add a language model') }}
    </button>
    <LanguageModelForm
      v-else
      :key="editedConnection?.id ?? 'new'"
      :saved-connection="editedConnection"
      @close="formState = { status: 'closed' }"
    />
  </div>
</template>
