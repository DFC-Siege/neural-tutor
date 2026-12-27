import { ref } from 'vue'
import { applyLanguage } from '../localization/language'
import type { LanguageCode } from '../localization/translate'
import { sendRequest, ServerError } from '../server/request'

export type User = { id: string; email: string; language: LanguageCode | null }

export type Credentials = { email: string; password: string }

export type AccountState =
  { status: 'unknown' } | { status: 'logged_out' } | { status: 'logged_in'; user: User }

export const accountState = ref<AccountState>({ status: 'unknown' })

export async function loadAccount() {
  try {
    const user = await sendRequest<User>('GET', '/account')
    await showAccount(user)
  } catch (error) {
    if (!(error instanceof ServerError && error.status === 401)) {
      throw error
    }
    accountState.value = { status: 'logged_out' }
  }
}

export async function register(credentials: Credentials) {
  const user = await sendRequest<User>('POST', '/account', credentials)
  await showAccount(user)
}

export async function logIn(credentials: Credentials) {
  const user = await sendRequest<User>('POST', '/session', credentials)
  await showAccount(user)
}

async function showAccount(user: User) {
  await applyLanguage(user.language).catch(() => undefined)
  accountState.value = { status: 'logged_in', user }
}

export async function logOut() {
  await sendRequest<void>('DELETE', '/session')
  showLoginPage()
}

export function showLoginPage() {
  window.location.assign('/account')
}

export type RegistrationPolicy = 'open' | 'closed'

export async function loadRegistrationPolicy() {
  return (await sendRequest<{ policy: RegistrationPolicy }>('GET', '/registration')).policy
}
