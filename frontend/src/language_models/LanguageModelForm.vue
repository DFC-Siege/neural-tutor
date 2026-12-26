<script setup lang="ts">
import { computed, ref } from 'vue'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useServerAction } from '../server/server_action'
import {
  addLanguageModel,
  changeLanguageModel,
  providerNames,
  type IdentifiedConnection,
  type LanguageModelConnection,
  type LanguageModelConnectionSummary,
  type LanguageModelProvider,
  type OptionalApiKeyChange,
  type RequiredApiKeyChange,
} from './language_model_connection'

type ConnectionSuggestion = { modelName: string; baseUrl: string }

const suggestions: Record<LanguageModelProvider, ConnectionSuggestion> = {
  anthropic: { modelName: 'claude-opus-5-6', baseUrl: '' },
  ollama: { modelName: 'qwen3.5:4b', baseUrl: 'http://localhost:11434/v1' },
  open_ai_compatible: { modelName: '', baseUrl: 'https://openrouter.ai/api/v1' },
}

const props = defineProps<{ savedConnection: IdentifiedConnection | null }>()
const emit = defineEmits<{ close: [] }>()

const { state, runAction } = useServerAction()
const provider = ref<LanguageModelProvider>('anthropic')
const baseUrl = ref(suggestions.anthropic.baseUrl)
const modelName = ref(suggestions.anthropic.modelName)
const apiKey = ref('')
const savedApiKeyAction = ref<OptionalApiKeyChange['action']>('keep')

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
  if (connection.provider !== 'anthropic') {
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
    if (props.savedConnection === null) {
      await addLanguageModel(buildConnection())
    } else {
      await changeLanguageModel(props.savedConnection.id, buildConnection())
    }
    emit('close')
  })
}
</script>

<template>
  <form class="grid max-w-form gap-4" @submit.prevent="submit">
    <label class="field-label">
      Provider
      <select class="text-field" v-model="provider" @change="prepareSelectedProvider">
        <option v-for="(name, value) in providerNames" :key="value" :value="value">
          {{ name }}
        </option>
      </select>
    </label>
    <label v-if="provider !== 'anthropic'" class="field-label">
      Address
      <input class="text-field" v-model="baseUrl" type="url" required />
    </label>
    <label class="field-label">
      Model
      <input class="text-field" v-model="modelName" required />
    </label>
    <label v-if="hasSavedApiKey" class="field-label">
      Saved API key
      <select class="text-field" v-model="savedApiKeyAction">
        <option value="keep">Keep</option>
        <option value="replace">Replace</option>
        <option v-if="provider === 'open_ai_compatible'" value="remove">Remove</option>
      </select>
    </label>
    <label
      v-if="provider !== 'ollama' && (!hasSavedApiKey || savedApiKeyAction === 'replace')"
      class="field-label"
    >
      API key
      <input
        class="text-field"
        v-model="apiKey"
        type="password"
        autocomplete="off"
        :required="hasSavedApiKey || provider === 'anthropic'"
      />
      <small v-if="!hasSavedApiKey && provider === 'open_ai_compatible'" class="text-muted">
        Leave empty when the server needs no key
      </small>
    </label>
    <small v-if="provider !== 'ollama'" class="text-muted">
      Your key is stored encrypted and is never shown again.
    </small>
    <div class="flex gap-2">
      <button type="submit" class="primary-button" :disabled="state.status === 'running'">
        Save
      </button>
      <button type="button" class="button" @click="emit('close')">Close</button>
    </div>
    <ActionFeedback :state="state" running-message="One moment…" />
  </form>
</template>
