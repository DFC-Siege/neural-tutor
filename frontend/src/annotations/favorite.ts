import { ref } from 'vue'
import { sendRequest } from '../server/request'

export const favoriteSubjectIds = ref<ReadonlySet<string>>(new Set())

export async function reloadFavorites() {
  favoriteSubjectIds.value = new Set(await sendRequest<string[]>('GET', '/favorites'))
}

export async function toggleFavorite(subjectId: string) {
  const method = favoriteSubjectIds.value.has(subjectId) ? 'DELETE' : 'PUT'
  await sendRequest<void>(method, `/subjects/${subjectId}/favorite`)
  await reloadFavorites()
}
