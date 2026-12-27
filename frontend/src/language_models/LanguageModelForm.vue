<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate } from '../localization/translate'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useServerAction } from '../server/server_action'
import {
  providerNames,
  type LanguageModelConnection,
  type LanguageModelConnectionSummary,
  type LanguageModelProvider,
  type NamedConnection,
  type OptionalApiKeyChange,
  type RequiredApiKeyChange,
} from './language_model_connection'

type ConnectionSuggestion = { modelName: string; baseUrl: string }

const suggestions: Record<LanguageModelProvider, ConnectionSuggestion> = {
  claude_code: { modelName: 'sonnet', baseUrl: '' },
  anthropic: { modelName: 'claude-opus-5-6', baseUrl: '' },
  ollama: { modelName: 'qwen3.5:4b', baseUrl: 'http://localhost:11434/v1' },
  open_ai_compatible: { modelName: '', baseUrl: 'https://openrouter.ai/api/v1' },
}

const props = defineProps<{
  savedConnection: LanguageModelConnectionSummary | null
  savedName: string | null
  availableProviders: LanguageModelProvider[]
  keyNotice: string
  save: (model: NamedConnection) => Promise<void>
}>()
const emit = defineEmits<{ close: [] }>()

const { state, runAction } = useServerAction()
const displayName = ref(props.savedName ?? '')
const provider = ref<LanguageModelProvider>('anthropic')
const baseUrl = ref(suggestions.anthropic.baseUrl)
const modelName = ref(suggestions.anthropic.modelName)
const apiKey = ref('')
const savedApiKeyAction = ref<OptionalApiKeyChange['action']>('keep')

const usesAddress = computed(
  () => provider.value === 'ollama' || provider.value === 'open_ai_compatible',
)
const usesApiKey = computed(
  () => provider.value === 'anthropic' || provider.value === 'open_ai_compatible',
)
const hasSavedApiKey = computed(() => {
  const saved = props.savedConnection
  if (saved?.provider === 'open_ai_compatible') {
    return (
      provider.value === 'open_ai_compatible' &&
      saved.api_key_status === 'saved' &&
      URL.parse(saved.base_url)?.origin === URL.parse(baseUrl.value)?.origin
    )
  }
  return saved?.provider === 'anthropic' && provider.value === 'anthropic'
})

function prepareSelectedProvider() {
  apiKey.value = ''
  savedApiKeyAction.value = 'keep'
  if (props.savedConnection?.provider === provider.value) {
    showConnection(props.savedConnection)
  } else {
    modelName.value = suggestions[provider.value].modelName
    baseUrl.value = suggestions[provider.value].baseUrl
  }
}

function showConnection(connection: LanguageModelConnectionSummary) {
  provider.value = connection.provider
  modelName.value = connection.model_name
  if ('base_url' in connection) {
    baseUrl.value = connection.base_url
  }
}

if (props.savedConnection !== null) {
  showConnection(props.savedConnection)
}

function buildRequiredApiKeyChange(): RequiredApiKeyChange {
  return hasSavedApiKey.value && savedApiKeyAction.value === 'keep'
    ? { action: 'keep' }
    : { action: 'replace', api_key: apiKey.value }
}

function buildOptionalApiKeyChange(): OptionalApiKeyChange {
  const shouldRemove = hasSavedApiKey.value
    ? savedApiKeyAction.value === 'remove'
    : apiKey.value === ''
  return shouldRemove ? { action: 'remove' } : buildRequiredApiKeyChange()
}

function buildConnection(): LanguageModelConnection {
  switch (provider.value) {
    case 'claude_code':
      return { provider: 'claude_code', model_name: modelName.value }
    case 'anthropic':
      return {
        provider: 'anthropic',
        api_key: buildRequiredApiKeyChange(),
        model_name: modelName.value,
      }
    case 'ollama':
      return { provider: 'ollama', base_url: baseUrl.value, model_name: modelName.value }
    case 'open_ai_compatible':
      return {
        provider: 'open_ai_compatible',
        base_url: baseUrl.value,
        api_key: buildOptionalApiKeyChange(),
        model_name: modelName.value,
      }
  }
}

function submit() {
  return runAction(async () => {
    await props.save({ name: displayName.value, connection: buildConnection() })
    emit('close')
  })
}
</script>

<template>
  <form class="grid max-w-form gap-4" @submit.prevent="submit">
    <label class="field-label">
      {{ translate('Name') }}
      <input
        v-model="displayName"
        class="text-field"
        maxlength="60"
        :placeholder="translate('For example: Patient teacher')"
      />
      <small class="text-muted">
        {{ translate('This name is shown instead of the technical name of the model.') }}
      </small>
    </label>
    <label class="field-label">
      {{ translate('Provider') }}
      <select v-model="provider" class="text-field" @change="prepareSelectedProvider">
        <option v-for="name in availableProviders" :key="name" :value="name">
          {{ translate(providerNames[name]) }}
        </option>
      </select>
    </label>
    <label v-if="usesAddress" class="field-label">
      {{ translate('Address') }}
      <input v-model="baseUrl" class="text-field" type="url" required />
    </label>
    <label class="field-label">
      {{ translate('Model') }}
      <input v-model="modelName" class="text-field" required />
    </label>
    <label v-if="hasSavedApiKey" class="field-label">
      {{ translate('Saved API key') }}
      <select v-model="savedApiKeyAction" class="text-field">
        <option value="keep">{{ translate('Keep') }}</option>
        <option value="replace">{{ translate('Replace') }}</option>
        <option v-if="provider === 'open_ai_compatible'" value="remove">
          {{ translate('Remove') }}
        </option>
      </select>
    </label>
    <label
      v-if="usesApiKey && (!hasSavedApiKey || savedApiKeyAction === 'replace')"
      class="field-label"
    >
      {{ translate('API key') }}
      <input
        v-model="apiKey"
        class="text-field"
        type="password"
        autocomplete="off"
        :required="hasSavedApiKey || provider === 'anthropic'"
      />
      <small v-if="!hasSavedApiKey && provider === 'open_ai_compatible'" class="text-muted">
        {{ translate('Leave empty when the server needs no key') }}
      </small>
    </label>
    <small v-if="provider === 'claude_code'" class="text-muted">
      {{
        translate(
          'Uses the Claude Code login of the server, and its limits. Try sonnet, opus or haiku.',
        )
      }}
    </small>
    <small v-if="usesApiKey" class="text-muted">
      {{ keyNotice }}
    </small>
    <slot></slot>
    <div class="flex gap-2">
      <button type="submit" class="primary-button" :disabled="state.status === 'running'">
        {{ translate('Save') }}
      </button>
      <button type="button" class="button" @click="emit('close')">{{ translate('Close') }}</button>
    </div>
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </form>
</template>
