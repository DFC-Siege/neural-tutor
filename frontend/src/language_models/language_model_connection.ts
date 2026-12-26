import { sendRequest } from '../server/request'

export type LanguageModelProvider = 'anthropic' | 'open_ai_compatible'

export type ApiKeyChange =
  | { action: 'keep' }
  | { action: 'replace'; api_key: string }
  | { action: 'remove' }

export type ApiKeyStatus = 'saved' | 'absent'

export type LanguageModelConnection =
  | { provider: 'anthropic'; api_key: ApiKeyChange; model_name: string }
  | {
      provider: 'open_ai_compatible'
      base_url: string
      api_key: ApiKeyChange
      model_name: string
    }

export type LanguageModelConnectionSummary =
  | { provider: 'anthropic'; model_name: string }
  | {
      provider: 'open_ai_compatible'
      base_url: string
      model_name: string
      api_key_status: ApiKeyStatus
    }

export function loadLanguageModelConnection() {
  return sendRequest<LanguageModelConnectionSummary | null>('GET', '/language-model-connection')
}

export function saveLanguageModelConnection(connection: LanguageModelConnection) {
  return sendRequest<void>('PUT', '/language-model-connection', connection)
}
