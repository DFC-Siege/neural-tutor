<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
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

const router = useRouter()
const { state, runAction } = useServerAction()
const provider = ref<LanguageModelProvider>('anthropic')
const baseUrl = ref('http://localhost:11434/v1')
const modelName = ref('claude-opus-5-6')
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
  return saved !== null && provider.value === 'anthropic'
})

watch(provider, () => {
  savedApiKeyAction.value = 'keep'
})

onMounted(() =>
  runAction(async () => {
    const connection = await loadLanguageModelConnection()
    savedConnection.value = connection
    if (connection === null) {
      return
    }
    provider.value = connection.provider
    modelName.value = connection.model_name
    if (connection.provider === 'open_ai_compatible') {
      baseUrl.value = connection.base_url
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
    <h1>Your language model</h1>
    <p>Your key is stored encrypted and is never shown again.</p>
    <form @submit.prevent="submit">
      <label>
        Provider
        <select v-model="provider">
          <option value="anthropic">Anthropic</option>
          <option value="open_ai_compatible">OpenAI compatible (OpenAI, Ollama, OpenRouter…)</option>
        </select>
      </label>
      <label v-if="provider === 'open_ai_compatible'">
        Address
        <input v-model="baseUrl" type="url" required />
      </label>
      <label>
        Model
        <input v-model="modelName" required />
      </label>
      <label v-if="hasSavedApiKey">
        Saved API key
        <select v-model="savedApiKeyAction">
          <option value="keep">Keep</option>
          <option value="replace">Replace</option>
          <option v-if="provider === 'open_ai_compatible'" value="remove">Remove</option>
        </select>
      </label>
      <label v-if="!hasSavedApiKey || savedApiKeyAction === 'replace'">
        API key
        <input
          v-model="apiKey"
          type="password"
          autocomplete="off"
          :required="hasSavedApiKey || provider === 'anthropic'"
        />
        <small v-if="!hasSavedApiKey && provider === 'open_ai_compatible'">
          Leave empty for a local model
        </small>
      </label>
      <button type="submit" :disabled="state.status === 'running'">Save</button>
      <RouterLink :to="{ name: 'knowledge_graph' }">Back to the graph</RouterLink>
      <ActionFeedback :state="state" running-message="One moment…" />
    </form>
  </main>
</template>
