<script setup lang="ts">
import { onMounted, ref } from 'vue'
import {
  providerNames,
  type LanguageModelConnectionSummary,
  type LanguageModelProvider,
  type NamedConnection,
} from '../../src/language_models/language_model_connection'
import LanguageModelForm from '../../src/language_models/LanguageModelForm.vue'
import { translate } from '../../src/localization/translate'
import { useServerAction } from '../../src/server/server_action'
import ActionFeedback from '../../src/user_interface/ActionFeedback.vue'
import {
  deleteSharedModel,
  loadSharedModel,
  saveSharedModel,
  type SharedModelSettings,
} from '../administration'

const suggestedLimit = 100
const availableProviders: LanguageModelProvider[] = ['anthropic', 'open_ai_compatible']

const { state, runAction } = useServerAction()
const sharedModel = ref<SharedModelSettings<LanguageModelConnectionSummary> | null>()
const monthlyRequestLimit = ref(suggestedLimit)
const isEditing = ref(false)

onMounted(() => runAction(reloadModel))

async function reloadModel() {
  sharedModel.value = await loadSharedModel()
}

function openForm() {
  monthlyRequestLimit.value = sharedModel.value?.monthly_request_limit ?? suggestedLimit
  isEditing.value = true
}

async function save(model: NamedConnection) {
  await saveSharedModel({ ...model, monthly_request_limit: monthlyRequestLimit.value })
  await reloadModel()
}

function confirmDeletion() {
  if (
    window.confirm(translate('Stop sharing this model? Everyone who uses it needs another one.'))
  ) {
    return runAction(async () => {
      await deleteSharedModel()
      await reloadModel()
    })
  }
}
</script>

<template>
  <section class="grid grid-cols-1 gap-5">
    <h1 class="page-title">{{ translate('Language model') }}</h1>
    <p class="text-muted">
      {{
        translate(
          'Share one language model with users who have no key of their own. You choose who may use it on the page with users.',
        )
      }}
    </p>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    <LanguageModelForm
      v-if="isEditing"
      :saved-connection="sharedModel?.connection ?? null"
      :saved-name="sharedModel?.name ?? null"
      :available-providers="availableProviders"
      :key-notice="
        translate(
          'The key is never shown again, but someone with full access to the server or a backup can read it. Use a separate key with a low spending limit.',
        )
      "
      :save="save"
      @close="isEditing = false"
    >
      <label class="field-label">
        {{ translate('Requests per user each month') }}
        <input
          v-model.number="monthlyRequestLimit"
          class="text-field"
          type="number"
          min="1"
          max="1000000"
          required
        />
        <small class="text-muted">
          {{
            translate(
              'A new lesson takes one to six requests, depending on what the user turned on. Checking lessons and making tools use at most half of the limit.',
            )
          }}
        </small>
      </label>
    </LanguageModelForm>
    <div
      v-else-if="sharedModel"
      class="flex flex-wrap items-center gap-3 rounded-control border border-border bg-surface px-control-x py-control-y"
    >
      <div class="grid flex-1">
        {{ sharedModel.name ?? sharedModel.connection.model_name }}
        <small class="text-muted">
          {{ translate(providerNames[sharedModel.connection.provider]) }} ·
          {{ sharedModel.connection.model_name }} ·
          {{
            translate('{count} requests per user each month', {
              count: sharedModel.monthly_request_limit,
            })
          }}
        </small>
      </div>
      <button type="button" class="icon-button" @click="openForm">{{ translate('Edit') }}</button>
      <button type="button" class="icon-button" @click="confirmDeletion">
        {{ translate('Stop sharing') }}
      </button>
    </div>
    <button
      v-else-if="sharedModel === null"
      type="button"
      class="button justify-self-start"
      @click="openForm"
    >
      {{ translate('Share a language model') }}
    </button>
  </section>
</template>
