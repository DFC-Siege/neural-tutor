<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { belongsToQuestion, deleteMedia, type MediaItem } from './media'

const props = defineProps<{ media: MediaItem[]; reloadMedia: () => Promise<void> }>()

const { state, runAction } = useServerAction()
const questionMedia = computed(() => props.media.filter(belongsToQuestion))
const imageIds = computed(() =>
  questionMedia.value.filter(({ caption }) => caption === '').map(({ id }) => id),
)

function describeRemoval({ id, caption }: MediaItem) {
  return caption === ''
    ? translate('Remove image {number} from the server', { number: imageIds.value.indexOf(id) + 1 })
    : translate('Remove {name} from the server', { name: caption })
}

function remove(mediaId: string) {
  return runAction(async () => {
    await deleteMedia(mediaId)
    await props.reloadMedia()
  })
}
</script>

<template>
  <ul v-if="questionMedia.length > 0" class="my-3 flex flex-wrap items-end gap-2">
    <li v-for="item in questionMedia" :key="item.id" class="attachment-chip">
      <a
        v-if="item.content.kind === 'question_image'"
        :href="`/api/media/${item.id}/image`"
        target="_blank"
        rel="noopener"
      >
        <img
          :src="`/api/media/${item.id}/image`"
          :alt="translate('Image with this question')"
          class="max-h-48 rounded-xs object-contain"
        />
      </a>
      <span v-else class="truncate" :title="item.caption">{{ item.caption }}</span>
      <button
        type="button"
        class="icon-button"
        :title="describeRemoval(item)"
        :aria-label="describeRemoval(item)"
        :disabled="state.status === 'running'"
        @click="remove(item.id)"
      >
        ×
      </button>
    </li>
  </ul>
  <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
</template>
