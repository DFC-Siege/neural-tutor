<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import DiagramView from './DiagramView.vue'
import MediaForm from './MediaForm.vue'
import { deleteMedia, drawDiagram, belongsToQuestion, type MediaItem } from './media'
import { searchVideos, videoSearches } from './video_search'

const props = defineProps<{
  inquiryId: string
  media: MediaItem[]
  reloadMedia: () => Promise<void>
}>()

const { state, runAction, cancelAction } = useServerAction()
const isAddingMedia = ref(false)
const lessonMedia = computed(() => props.media.filter((item) => !belongsToQuestion(item)))
const videoSearch = computed(() => videoSearches.value[props.inquiryId])

function draw() {
  return runAction(async (cancellation) => {
    await drawDiagram(props.inquiryId, cancellation)
    await props.reloadMedia()
  })
}

function remove(mediaId: string) {
  return runAction(async () => {
    await deleteMedia(mediaId)
    await props.reloadMedia()
  })
}

function finishAdding() {
  isAddingMedia.value = false
  return runAction(props.reloadMedia)
}
</script>

<template>
  <div class="grid gap-3">
    <figure v-for="{ id, caption, content } in lessonMedia" :key="id" class="mt-3 grid gap-1">
      <DiagramView v-if="content.kind === 'diagram'" :diagram="content" :description="caption" />
      <img
        v-else-if="content.kind === 'image'"
        class="max-h-(--size-media) rounded-control object-contain"
        :src="`/api/media/${id}/image`"
        :alt="caption"
      />
      <iframe
        v-else-if="content.kind === 'youtube_video'"
        class="aspect-video w-full rounded-control"
        :src="`https://www.youtube-nocookie.com/embed/${content.video_id}`"
        :title="caption || translate('Video')"
        referrerpolicy="strict-origin-when-cross-origin"
        allowfullscreen
        loading="lazy"
      ></iframe>
      <figcaption class="flex items-center justify-between text-sm text-muted">
        {{ caption }}
        <button type="button" class="icon-button" @click="remove(id)">
          {{ translate('Remove') }}
        </button>
      </figcaption>
    </figure>
    <ActionFeedback
      v-if="videoSearch && videoSearch.status !== 'finished'"
      :state="videoSearch"
      :running-message="translate('Looking for a video that explains this well…')"
    />
    <p v-else-if="videoSearch?.foundCount === 0" class="text-sm text-muted">
      {{ translate('No video explained this well enough.') }}
    </p>
    <ActionFeedback
      :state="state"
      :running-message="translate('One moment…')"
      :cancel="cancelAction"
    />
    <MediaForm
      v-if="isAddingMedia"
      :inquiry-id="inquiryId"
      @added="finishAdding"
      @close="isAddingMedia = false"
    />
    <div v-else-if="state.status !== 'running'" class="-ml-2 flex gap-1 text-sm">
      <button type="button" class="icon-button" @click="draw">{{ translate('Draw this') }}</button>
      <button
        v-if="videoSearch?.status !== 'running'"
        type="button"
        class="icon-button"
        @click="searchVideos(inquiryId)"
      >
        {{ translate('Find a video') }}
      </button>
      <button type="button" class="icon-button" @click="isAddingMedia = true">
        {{ translate('Add image or video') }}
      </button>
    </div>
  </div>
</template>
