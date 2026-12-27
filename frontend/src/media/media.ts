import { sendRequest } from '../server/request'
import { readAsBase64 } from './question_images'

export type Diagram = {
  boxes: string[]
  arrows: { from_box: number; to_box: number; label: string }[]
}

export type MediaContent =
  | ({ kind: 'diagram' } & Diagram)
  | { kind: 'image' }
  | { kind: 'question_image' }
  | { kind: 'youtube_video'; video_id: string }

export type MediaItem = { id: string; inquiry_id: string; caption: string; content: MediaContent }

export function loadMedia(subjectId: string) {
  return sendRequest<MediaItem[]>('GET', `/subjects/${subjectId}/media`)
}

export function isQuestionImage({ content }: MediaItem) {
  return content.kind === 'question_image'
}

export function drawDiagram(inquiryId: string, cancellation: AbortSignal) {
  return sendRequest<void>('POST', `/inquiries/${inquiryId}/diagrams`, undefined, cancellation)
}

export function addVideo(inquiryId: string, url: string, caption: string) {
  return sendRequest<void>('POST', `/inquiries/${inquiryId}/videos`, { url, caption })
}

export async function addImage(inquiryId: string, file: File, caption: string) {
  const image = await readAsBase64(file)
  await sendRequest<void>('POST', `/inquiries/${inquiryId}/images`, { image, caption })
}

export function deleteMedia(mediaId: string) {
  return sendRequest<void>('DELETE', `/media/${mediaId}`)
}
