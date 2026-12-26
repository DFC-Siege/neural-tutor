<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useServerAction } from '../server/server_action'
import {
  loadLanguageModelConnection,
  saveLanguageModelConnection,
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

const router = useRouter()
const { state, runAction } = useServerAction()
const provider = ref<LanguageModelProvider>('anthropic')
const baseUrl = ref(suggestions.anthropic.baseUrl)
const modelName = ref(suggestions.anthropic.modelName)
const apiKey = ref('')
const savedApiKeyAction = ref<OptionalApiKeyChange['action']>('keep')
const savedConnection = ref<LanguageModelConnectionSummary | null>(null)

const hasSavedApiKey = computed(() => {
  const saved = savedConnection.value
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
  if (savedConnection.value?.provider === provider.value) {
    showConnection(savedConnection.value)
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

onMounted(() =>
  runAction(async () => {
    const connection = await loadLanguageModelConnection()
    savedConnection.value = connection
    if (connection !== null) {
      showConnection(connection)
    }
  }),
)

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
    await saveLanguageModelConnection(buildConnection())
    await router.push({ name: 'knowledge_graph' })
  })
}
</script>

<template>
  <main class="form-page">
    <h1 class="page-title">Your language model</h1>
    <p class="my-4">Your key is stored encrypted and is never shown again.</p>
    <form class="grid gap-4" @submit.prevent="submit">
      <label class="field-label">
        Provider
        <select class="text-field" v-model="provider" @change="prepareSelectedProvider">
          <option value="anthropic">Anthropic</option>
          <option value="ollama">Local model (Ollama)</option>
          <option value="open_ai_compatible">OpenAI compatible (OpenAI, OpenRouter…)</option>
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
      <button type="submit" class="primary-button" :disabled="state.status === 'running'">Save</button>
      <RouterLink class="text-link" :to="{ name: 'knowledge_graph' }">Back to the graph</RouterLink>
      <ActionFeedback :state="state" running-message="One moment…" />
    </form>
  </main>
</template>
