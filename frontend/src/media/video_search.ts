import { ref } from 'vue'
import { describeError, sendRequest } from '../server/request'

export type VideoSearch =
  | { status: 'running' }
  | { status: 'finished'; foundCount: number }
  | { status: 'failed'; message: string }

export const videoSearches = ref<Record<string, VideoSearch>>({})

export async function searchVideos(inquiryId: string): Promise<VideoSearch> {
  videoSearches.value[inquiryId] = { status: 'running' }
  const outcome = await requestVideos(inquiryId)
  videoSearches.value[inquiryId] = outcome
  return outcome
}

export async function searchVideosForNewLesson(inquiryId: string) {
  const outcome = await searchVideos(inquiryId)
  if (outcome.status !== 'finished' || outcome.foundCount === 0) {
    delete videoSearches.value[inquiryId]
  }
}

async function requestVideos(inquiryId: string): Promise<VideoSearch> {
  try {
    const path = `/inquiries/${inquiryId}/video-searches`
    const { found_count } = await sendRequest<{ found_count: number }>('POST', path)
    return { status: 'finished', foundCount: found_count }
  } catch (error) {
    return { status: 'failed', message: describeError(error) }
  }
}
