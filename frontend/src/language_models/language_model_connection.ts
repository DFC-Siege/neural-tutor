import { ref } from 'vue'
import { translate, type TranslationKey } from '../localization/translate'
import { sendRequest } from '../server/request'

export type LanguageModelProvider = 'claude_code' | 'anthropic' | 'ollama' | 'open_ai_compatible'

export type RequiredApiKeyChange = { action: 'keep' } | { action: 'replace'; api_key: string }

export type OptionalApiKeyChange = RequiredApiKeyChange | { action: 'remove' }

export type ApiKeyStatus = 'saved' | 'absent'

export type LanguageModelConnection =
  | { provider: 'anthropic'; api_key: RequiredApiKeyChange; model_name: string }
  | { provider: 'claude_code'; model_name: string }
  | { provider: 'ollama'; base_url: string; model_name: string }
  | {
      provider: 'open_ai_compatible'
      base_url: string
      api_key: OptionalApiKeyChange
      model_name: string
    }

export type LanguageModelConnectionSummary =
  | { provider: 'anthropic'; model_name: string }
  | { provider: 'claude_code'; model_name: string }
  | { provider: 'ollama'; base_url: string; model_name: string }
  | {
      provider: 'open_ai_compatible'
      base_url: string
      model_name: string
      api_key_status: ApiKeyStatus
    }

export type OwnConnection = LanguageModelConnectionSummary & { id: string }

export type IdentifiedConnection = OwnConnection | { provider: 'shared'; id: string }

export type SharedModel = {
  model_name: string
  monthly_request_limit: number
  used_request_count: number
}

export type ModelPurpose = 'web_search' | 'lesson_review' | 'tool_building'

export type LanguageModels = {
  connections: IdentifiedConnection[]
  selected_id: string | null
  web_search_id: string | null
  lesson_review_id: string | null
  tool_building_id: string | null
  claude_code: 'enabled' | 'disabled'
  shared_model: SharedModel | null
}

export const providerNames: Record<LanguageModelProvider, TranslationKey> = {
  claude_code: 'Claude Code on the server',
  anthropic: 'Anthropic',
  ollama: 'Local model (Ollama)',
  open_ai_compatible: 'OpenAI compatible (OpenAI, OpenRouter…)',
}

export const languageModels = ref<LanguageModels>()

export async function reloadLanguageModels() {
  languageModels.value = await sendRequest<LanguageModels>('GET', '/language-models')
}

export function describeModel(connection: IdentifiedConnection): string {
  if (connection.provider !== 'shared') {
    return connection.model_name
  }
  return languageModels.value?.shared_model?.model_name ?? translate('Provided by this server')
}

export function describeProvider({ provider }: IdentifiedConnection): string {
  return translate(provider === 'shared' ? 'Provided by this server' : providerNames[provider])
}

export async function addLanguageModel(
  connection: LanguageModelConnection | { provider: 'shared' },
) {
  await sendRequest<void>('POST', '/language-models', connection)
  await reloadLanguageModels()
}

export async function changeLanguageModel(id: string, connection: LanguageModelConnection) {
  await sendRequest<void>('PUT', `/language-models/${id}`, connection)
  await reloadLanguageModels()
}

export async function selectLanguageModel(id: string) {
  await sendRequest<void>('PUT', `/language-models/${id}/selection`)
  await reloadLanguageModels()
}

export async function selectModelFor(purpose: ModelPurpose, id: string | null) {
  await (id === null
    ? sendRequest<void>('DELETE', `/language-model-purposes/${purpose}`)
    : sendRequest<void>('PUT', `/language-models/${id}/purposes/${purpose}`))
  await reloadLanguageModels()
}

export async function deleteLanguageModel(id: string) {
  await sendRequest<void>('DELETE', `/language-models/${id}`)
  await reloadLanguageModels()
}
