<script setup lang="ts">
import { ref } from 'vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { addImage, addVideo } from './media'

const props = defineProps<{ inquiryId: string }>()
const emit = defineEmits<{ added: []; close: [] }>()

const { state, runAction } = useServerAction()
const selectedKind = ref<'image' | 'video'>('image')
const image = ref<File>()
const videoUrl = ref('')
const caption = ref('')

function chooseImage(event: Event) {
  if (event.target instanceof HTMLInputElement) {
    image.value = event.target.files?.[0]
  }
}

function submit() {
  return runAction(async () => {
    if (selectedKind.value === 'video') {
      await addVideo(props.inquiryId, videoUrl.value, caption.value)
    } else if (image.value !== undefined) {
      await addImage(props.inquiryId, image.value, caption.value)
    }
    emit('added')
  })
}
</script>

<template>
  <form class="grid max-w-form gap-2" @submit.prevent="submit">
    <select v-model="selectedKind" class="text-field" aria-label="Kind of media">
      <option value="image">Image</option>
      <option value="video">YouTube video</option>
    </select>
    <input
      v-if="selectedKind === 'image'"
      type="file"
      class="text-field"
      accept="image/png,image/jpeg,image/gif,image/webp"
      aria-label="Image"
      required
      @change="chooseImage"
    />
    <input
      v-else
      v-model="videoUrl"
      type="url"
      class="text-field"
      placeholder="https://www.youtube.com/watch?v=…"
      aria-label="Address of the video"
      required
    />
    <input
      v-model="caption"
      class="text-field"
      placeholder="Caption (optional)"
      aria-label="Caption"
    />
    <div class="flex gap-2">
      <button type="submit" class="primary-button" :disabled="state.status === 'running'">
        Add
      </button>
      <button
        type="button"
        class="button"
        :disabled="state.status === 'running'"
        @click="$emit('close')"
      >
        Close
      </button>
    </div>
    <ActionFeedback :state="state" running-message="Adding…" />
  </form>
</template>
