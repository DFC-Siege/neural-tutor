import { sendRequest } from '../server/request'
import { showAccount, type Credentials, type LoggedInUser } from './account'

export type Recovery = { email: string; recovery_code: string; new_password: string }

export async function recoverAccount(recovery: Recovery) {
  await showAccount(await sendRequest<LoggedInUser>('POST', '/account/recovery', recovery))
}

export function replaceTemporaryPassword(credentials: Credentials, newPassword: string) {
  return openWithNewPassword('/account/first-password', credentials, newPassword)
}

export function startOver(credentials: Credentials, newPassword: string) {
  return openWithNewPassword('/account/fresh-start', credentials, newPassword)
}

export async function changePassword(password: string, newPassword: string) {
  await sendRequest('PUT', '/account/password', { password, new_password: newPassword })
}

export async function renewRecoveryCode(password: string) {
  const response = await sendRequest<{ recovery_code: string }>('POST', '/account/recovery-code', {
    password,
  })
  return response.recovery_code
}

async function openWithNewPassword(path: string, credentials: Credentials, newPassword: string) {
  const request = { ...credentials, new_password: newPassword }
  return showAccount(await sendRequest<LoggedInUser>('POST', path, request))
}
