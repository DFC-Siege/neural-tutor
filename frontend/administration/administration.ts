import type { Credentials, RegistrationPolicy } from '../src/accounts/account'
import type {
  ConnectionName,
  LanguageModelConnection,
  LanguageModelConnectionSummary,
  ModelTask,
} from '../src/language_models/language_model_connection'
import { sendRequest } from '../src/server/request'

export type Administrator = { id: string; email: string }

export type ManagedUser = {
  id: string
  email: string
  created_at: string
  subject_count: number
  shared_models: SharedModelAccess[]
}

export type SharedModelAccess = {
  shared_model_id: string
  monthly_request_limit: number | null
  used_request_count: number
}

type SharedModelRules = ConnectionName & { tasks: ModelTask[]; monthly_request_limit: number }

export type SharedModelSettings = SharedModelRules & { connection: LanguageModelConnection }

export type ManagedSharedModel = SharedModelRules & {
  id: string
  connection: LanguageModelConnectionSummary
  is_default: boolean
}

export function loadCurrentAdministrator() {
  return sendRequest<Administrator>('GET', '/session')
}

export function logIn(credentials: Credentials) {
  return sendRequest<Administrator>('POST', '/session', credentials)
}

export function logOut() {
  return sendRequest<void>('DELETE', '/session')
}

export async function loadRegistrationPolicy() {
  return (await sendRequest<{ policy: RegistrationPolicy }>('GET', '/registration')).policy
}

export function changeRegistrationPolicy(policy: RegistrationPolicy) {
  return sendRequest<void>('PUT', '/registration', { policy })
}

export function loadUsers() {
  return sendRequest<ManagedUser[]>('GET', '/users')
}

export function addUser(credentials: Credentials) {
  return sendRequest<void>('POST', '/users', credentials)
}

export function changeUserPassword(userId: string, password: string) {
  return sendRequest<void>('PUT', `/users/${userId}/password`, { password })
}

export function allowSharedModel(userId: string, modelId: string, limit: number | null) {
  return sendRequest<void>('PUT', `/users/${userId}/shared-language-models/${modelId}`, {
    monthly_request_limit: limit,
  })
}

export function refuseSharedModel(userId: string, modelId: string) {
  return sendRequest<void>('DELETE', `/users/${userId}/shared-language-models/${modelId}`)
}

export function loadSharedModels() {
  return sendRequest<ManagedSharedModel[]>('GET', '/shared-language-models')
}

export function addSharedModel(settings: SharedModelSettings) {
  return sendRequest<void>('POST', '/shared-language-models', settings)
}

export function changeSharedModel(modelId: string, settings: SharedModelSettings) {
  return sendRequest<void>('PUT', `/shared-language-models/${modelId}`, settings)
}

export function changeDefaultModel({ id, is_default }: ManagedSharedModel) {
  const path = `/shared-language-models/${id}/default`
  return sendRequest<void>(is_default ? 'DELETE' : 'PUT', path)
}

export function deleteSharedModel(modelId: string) {
  return sendRequest<void>('DELETE', `/shared-language-models/${modelId}`)
}

export function deleteUser(userId: string) {
  return sendRequest<void>('DELETE', `/users/${userId}`)
}

export function loadAdministrators() {
  return sendRequest<Administrator[]>('GET', '/administrators')
}

export function addAdministrator(credentials: Credentials) {
  return sendRequest<void>('POST', '/administrators', credentials)
}

export function deleteAdministrator(administratorId: string) {
  return sendRequest<void>('DELETE', `/administrators/${administratorId}`)
}
