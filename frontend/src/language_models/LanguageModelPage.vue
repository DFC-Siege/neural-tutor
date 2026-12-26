<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useServerAction } from '../server/server_action'
import {
  loadLanguageModelConnection,
  saveLanguageModelConnection,
  type ApiKeyChange,
  type LanguageModelConnection,
  type LanguageModelProvider,
} from './language_model_connection'

const router = useRouter()
const { state, runAction } = useServerAction()
const provider = ref<LanguageModelProvider>('anthropic')
const baseUrl = ref('http://localhost:11434/v1')
const modelName = ref('claude-opus-5-6')
const apiKey = ref('')
const shouldRemoveApiKey = ref(false)
const providerWithSavedApiKey = ref<LanguageModelProvider>()
const hasSavedApiKey = computed(() => provider.value === providerWithSavedApiKey.value)

onMounted(() =>
  runAction(async () => {
    const connection = await loadLanguageModelConnection()
    if (connection === null) {
      return
    }
    provider.value = connection.provider
    modelName.value = connection.model_name
    if (connection.provider === 'open_ai_compatible') {
      baseUrl.value = connection.base_url
    }
    if (connection.provider === 'anthropic' || connection.api_key_status === 'saved') {
      providerWithSavedApiKey.value = connection.provider
    }
  }),
)

function buildApiKeyChange(): ApiKeyChange {
  if (apiKey.value !== '') {
    return { action: 'replace', api_key: apiKey.value }
  }
  return shouldRemoveApiKey.value ? { action: 'remove' } : { action: 'keep' }
}

function buildConnection(): LanguageModelConnection {
  switch (provider.value) {
    case 'anthropic':
      return { provider: 'anthropic', api_key: buildApiKeyChange(), model_name: modelName.value }
    case 'open_ai_compatible':
      return {
        provider: 'open_ai_compatible',
        base_url: baseUrl.value,
        api_key: buildApiKeyChange(),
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
      <label>
        API key
        <input
          v-model="apiKey"
          type="password"
          autocomplete="off"
          :required="provider === 'anthropic' && !hasSavedApiKey"
        />
        <small v-if="hasSavedApiKey">Leave empty to keep your saved key</small>
        <small v-else-if="provider === 'open_ai_compatible'">Leave empty for a local model</small>
      </label>
      <label v-if="hasSavedApiKey && provider === 'open_ai_compatible'" class="checkbox-label">
        <input v-model="shouldRemoveApiKey" type="checkbox" />
        Remove the saved key
      </label>
      <button type="submit" :disabled="state.status === 'running'">Save</button>
      <RouterLink :to="{ name: 'knowledge_graph' }">Back to the graph</RouterLink>
      <ActionFeedback :state="state" running-message="One moment…" />
    </form>
  </main>
</template>
