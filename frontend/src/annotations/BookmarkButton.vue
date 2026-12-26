<script setup lang="ts">
import { computed } from 'vue'
import { useServerAction } from '../server/server_action'
import { bookmarkedInquiryIds, toggleBookmark } from './bookmark'

const props = defineProps<{ inquiryId: string }>()

const { state, runAction } = useServerAction()
const isBookmarked = computed(() => bookmarkedInquiryIds.value.has(props.inquiryId))
const description = computed(() => {
  if (state.value.status === 'failed') {
    return state.value.message
  }
  return isBookmarked.value ? 'Remove bookmark' : 'Bookmark this answer'
})
</script>

<template>
  <button
    type="button"
    class="icon-button text-xl leading-none"
    :class="{ 'text-highlight!': isBookmarked, 'text-error!': state.status === 'failed' }"
    :aria-label="description"
    :title="description"
    :aria-pressed="isBookmarked"
    @click="runAction(() => toggleBookmark(inquiryId))"
  >
    {{ isBookmarked ? '★' : '☆' }}
  </button>
</template>
