import { ref } from 'vue'
import type { Credentials } from '../src/accounts/account'
import { ServerError } from '../src/server/request'
import { loadCurrentAdministrator, logIn, logOut, type Administrator } from './administration'

type Session =
  | { status: 'unknown' }
  | { status: 'logged_out' }
  | { status: 'logged_in'; administrator: Administrator }

export const session = ref<Session>({ status: 'unknown' })

export async function loadSession() {
  try {
    session.value = { status: 'logged_in', administrator: await loadCurrentAdministrator() }
  } catch (error) {
    if (!(error instanceof ServerError && error.status === 401)) {
      throw error
    }
    showLogIn()
  }
}

export async function startSession(credentials: Credentials) {
  session.value = { status: 'logged_in', administrator: await logIn(credentials) }
}

export async function endSession() {
  await logOut()
  showLogIn()
}

export function showLogIn() {
  session.value = { status: 'logged_out' }
}
