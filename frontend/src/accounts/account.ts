import { ref } from 'vue'
import { forgetAppearance, type Appearance } from '../appearance/appearance'
import { showAccountAppearance } from '../appearance/account_appearance'
import { applyLanguage } from '../localization/language'
import type { LanguageCode } from '../localization/translate'
import { sendRequest, ServerError } from '../server/request'
import {
  showAccountCloudSettings,
  type CloudSettings,
} from '../subject_cloud/settings/cloud_settings'

export type User = {
  id: string
  email: string
  language: LanguageCode | null
  appearance: Appearance | null
  cloud_settings: CloudSettings | null
  has_saved_recovery_code: boolean
}

export type LoggedInUser = User & { new_recovery_code: string | null }

export type Credentials = { email: string; password: string }

export type AccountState =
  { status: 'unknown' } | { status: 'logged_out' } | { status: 'logged_in'; user: User }

export const accountState = ref<AccountState>({ status: 'unknown' })

export async function loadAccount() {
  try {
    await showUser(await sendRequest<User>('GET', '/account'))
  } catch (error) {
    if (!(error instanceof ServerError && error.status === 401)) {
      throw error
    }
    accountState.value = { status: 'logged_out' }
  }
}

export async function register(credentials: Credentials) {
  return showAccount(await sendRequest<LoggedInUser>('POST', '/account', credentials))
}

export async function logIn(credentials: Credentials) {
  return showAccount(await sendRequest<LoggedInUser>('POST', '/session', credentials))
}

export async function showAccount({ new_recovery_code: recoveryCode, ...user }: LoggedInUser) {
  await showUser(user)
  return recoveryCode
}

async function showUser(user: User) {
  await applyLanguage(user.language).catch(() => undefined)
  showAccountAppearance(user.appearance)
  showAccountCloudSettings(user.cloud_settings)
  accountState.value = { status: 'logged_in', user }
}

export async function logOut() {
  await sendRequest<void>('DELETE', '/session')
  forgetAppearance()
  showLoginPage()
}

export function showLoginPage() {
  window.location.assign('/account')
}

export function rememberSavedCode(isSaved: boolean) {
  if (accountState.value.status === 'logged_in') {
    accountState.value.user.has_saved_recovery_code = isSaved
  }
}

export type RegistrationPolicy = 'open' | 'closed'

export async function loadRegistrationPolicy() {
  return (await sendRequest<{ policy: RegistrationPolicy }>('GET', '/registration')).policy
}
