<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import {
  addLanguageModel,
  addSharedModel,
  changeLanguageModel,
  deleteLanguageModel,
  describeModel,
  describeProvider,
  languageModels,
  providerNames,
  reloadLanguageModels,
  selectLanguageModel,
  type IdentifiedConnection,
  type LanguageModelProvider,
  type NamedConnection,
  type OwnConnection,
} from './language_model_connection'
import LanguageModelForm from './LanguageModelForm.vue'
import SharedModelOffer from './SharedModelOffer.vue'

type FormState =
  { status: 'closed' } | { status: 'adding' } | { status: 'editing'; connection: OwnConnection }

const { state, runAction } = useServerAction()
const formState = ref<FormState>({ status: 'closed' })
const editedConnection = computed(() =>
  formState.value.status === 'editing' ? formState.value.connection : null,
)

const availableProviders = computed(() =>
  (Object.keys(providerNames) as LanguageModelProvider[]).filter(
    (name) => name !== 'claude_code' || languageModels.value?.claude_code === 'enabled',
  ),
)
const usesSharedModel = computed(() =>
  languageModels.value?.connections.some(({ provider }) => provider === 'shared'),
)

onMounted(() => runAction(reloadLanguageModels))

function save(model: NamedConnection) {
  return editedConnection.value === null
    ? addLanguageModel(model)
    : changeLanguageModel(editedConnection.value.id, model)
}

function confirmDeletion(connection: IdentifiedConnection) {
  if (window.confirm(translate('Remove {name}?', { name: describeModel(connection) }))) {
    formState.value = { status: 'closed' }
    return runAction(() => deleteLanguageModel(connection.id))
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
            {{ describeModel(connection) }}
            <small class="text-muted">{{ describeProvider(connection) }}</small>
          </span>
        </label>
        <button
          v-if="connection.provider !== 'shared'"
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
    <SharedModelOffer
      v-if="languageModels?.shared_model"
      :shared-model="languageModels.shared_model"
      :is-used="usesSharedModel === true"
      :is-disabled="state.status === 'running'"
      @use="runAction(addSharedModel)"
    />
    <p v-else-if="usesSharedModel" class="text-error">
      {{ translate('This server no longer provides you a language model.') }}
    </p>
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
      :saved-name="editedConnection?.name ?? null"
      :available-providers="availableProviders"
      :key-notice="translate('Your key is stored encrypted and is never shown again.')"
      :save="save"
      @close="formState = { status: 'closed' }"
    />
  </div>
</template>
