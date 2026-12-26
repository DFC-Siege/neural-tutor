<script setup lang="ts">
import { ref } from 'vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import DiagramView from './DiagramView.vue'
import MediaForm from './MediaForm.vue'
import { deleteMedia, drawDiagram, type MediaItem } from './media'

const props = defineProps<{ inquiryId: string; media: MediaItem[] }>()
const emit = defineEmits<{ changed: [] }>()

const { state, runAction, cancelAction } = useServerAction()
const isAddingMedia = ref(false)

function draw() {
  return runAction(async (cancellation) => {
    await drawDiagram(props.inquiryId, cancellation)
    emit('changed')
  })
}

function remove(mediaId: string) {
  return runAction(async () => {
    await deleteMedia(mediaId)
    emit('changed')
  })
}

function finishAdding() {
  isAddingMedia.value = false
  emit('changed')
}
</script>

<template>
  <div class="grid gap-3">
    <figure v-for="{ id, caption, content } in media" :key="id" class="mt-3 grid gap-1">
      <DiagramView v-if="content.kind === 'diagram'" :diagram="content" :description="caption" />
      <img
        v-else-if="content.kind === 'image'"
        class="max-h-[70dvh] rounded-control object-contain"
        :src="`/api/media/${id}/image`"
        :alt="caption"
      />
      <iframe
        v-else
        class="aspect-video w-full rounded-control"
        :src="`https://www.youtube-nocookie.com/embed/${content.video_id}`"
        :title="caption || 'Video'"
        referrerpolicy="strict-origin-when-cross-origin"
        allowfullscreen
        loading="lazy"
      ></iframe>
      <figcaption class="flex items-center justify-between text-sm text-muted">
        {{ caption }}
        <button type="button" class="icon-button" @click="remove(id)">Remove</button>
      </figcaption>
    </figure>
    <ActionFeedback :state="state" running-message="Drawing…" :cancel="cancelAction" />
    <MediaForm v-if="isAddingMedia" :inquiry-id="inquiryId" @added="finishAdding" @close="isAddingMedia = false" />
    <div v-else-if="state.status !== 'running'" class="-ml-2 flex gap-1 text-sm">
      <button type="button" class="icon-button" @click="draw">Draw this</button>
      <button type="button" class="icon-button" @click="isAddingMedia = true">
        Add image or video
      </button>
    </div>
  </div>
</template>
