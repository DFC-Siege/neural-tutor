import { sendRequest } from '../src/server/request'

export type Credentials = { email: string; password: string }

export type Administrator = { id: string; email: string }

export type ManagedUser = { id: string; email: string; created_at: string; subject_count: number }

export type RegistrationPolicy = 'open' | 'closed'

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
