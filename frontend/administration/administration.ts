import type { Credentials, RegistrationPolicy } from '../src/accounts/account'
import type {
  ConnectionName,
  LanguageModelConnection,
  LanguageModelConnectionSummary,
} from '../src/language_models/language_model_connection'
import { sendRequest } from '../src/server/request'

export type Administrator = { id: string; email: string }

export type ManagedUser = {
  id: string
  email: string
  created_at: string
  subject_count: number
  may_use_shared_model: boolean
  shared_request_count: number
}

export type SharedModelSettings<Connection> = ConnectionName & {
  connection: Connection
  monthly_request_limit: number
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

export function allowSharedModel(userId: string) {
  return sendRequest<void>('PUT', `/users/${userId}/shared-language-model`)
}

export function refuseSharedModel(userId: string) {
  return sendRequest<void>('DELETE', `/users/${userId}/shared-language-model`)
}

export function loadSharedModel() {
  return sendRequest<SharedModelSettings<LanguageModelConnectionSummary> | null>(
    'GET',
    '/shared-language-model',
  )
}

export function saveSharedModel(settings: SharedModelSettings<LanguageModelConnection>) {
  return sendRequest<void>('PUT', '/shared-language-model', settings)
}

export function deleteSharedModel() {
  return sendRequest<void>('DELETE', '/shared-language-model')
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
