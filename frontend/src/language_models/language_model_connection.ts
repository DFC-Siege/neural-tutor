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

export type ConnectionName = { name: string | null }

export type NamedConnection = ConnectionName & { connection: LanguageModelConnection }

export type OwnConnection = LanguageModelConnectionSummary & ConnectionName & { id: string }

export type SharedConnection = { provider: 'shared'; id: string; shared_model_id: string }

export type IdentifiedConnection = OwnConnection | SharedConnection

export type SharedModel = ConnectionName & {
  id: string
  model_name: string
  tasks: ModelTask[]
  monthly_request_limit: number
  used_request_count: number
  is_default: boolean
}

export type ModelPurpose = 'web_search' | 'lesson_review' | 'tool_building'

export type ModelTask = 'lessons' | ModelPurpose

export type LanguageModels = {
  connections: IdentifiedConnection[]
  selected_id: string | null
  web_search_id: string | null
  lesson_review_id: string | null
  tool_building_id: string | null
  claude_code: 'enabled' | 'disabled'
  shared_models: SharedModel[]
}

export const providerNames: Record<LanguageModelProvider, TranslationKey> = {
  claude_code: 'Claude Code on the server',
  anthropic: 'Anthropic',
  ollama: 'Local model (Ollama)',
  open_ai_compatible: 'OpenAI compatible (OpenAI, OpenRouter…)',
}

export const taskNames: Record<ModelTask, TranslationKey> = {
  lessons: 'Lessons and questions',
  web_search: 'Searching the web',
  lesson_review: 'Checking lessons',
  tool_building: 'Making tools',
}

export function describeTasks(tasks: ModelTask[]): string {
  return tasks.map((task) => translate(taskNames[task])).join(', ')
}

export const languageModels = ref<LanguageModels>()

export async function reloadLanguageModels() {
  languageModels.value = await sendRequest<LanguageModels>('GET', '/language-models')
}

export function findSharedModel({ shared_model_id }: SharedConnection) {
  return languageModels.value?.shared_models.find(({ id }) => id === shared_model_id)
}

export function isSuitableFor(connection: IdentifiedConnection, task: ModelTask): boolean {
  return (
    connection.provider !== 'shared' || findSharedModel(connection)?.tasks.includes(task) === true
  )
}

export function findSuitableConnections(task: ModelTask): IdentifiedConnection[] {
  return (
    languageModels.value?.connections.filter((connection) => isSuitableFor(connection, task)) ?? []
  )
}

export function describeModel(connection: IdentifiedConnection): string {
  if (connection.provider !== 'shared') {
    return connection.name ?? connection.model_name
  }
  const sharedModel = findSharedModel(connection)
  return sharedModel?.name ?? sharedModel?.model_name ?? translate('Provided by this server')
}

export function describeProvider(connection: IdentifiedConnection): string {
  if (connection.provider !== 'shared') {
    return `${translate(providerNames[connection.provider])} · ${connection.model_name}`
  }
  const modelName = findSharedModel(connection)?.model_name
  return [translate('Provided by this server'), modelName].filter(Boolean).join(' · ')
}

export async function addLanguageModel({ name, connection }: NamedConnection) {
  await sendRequest<void>('POST', '/language-models', { name, ...connection })
  await reloadLanguageModels()
}

export async function addSharedModel({ id }: SharedModel) {
  await sendRequest<void>('POST', '/language-models', {
    provider: 'shared',
    shared_model_id: id,
  })
  await reloadLanguageModels()
}

export async function changeLanguageModel(id: string, { name, connection }: NamedConnection) {
  await sendRequest<void>('PUT', `/language-models/${id}`, { name, ...connection })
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
