<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import { favoriteSubjectIds, toggleFavorite } from './favorite'

const props = defineProps<{ subjectId: string }>()

const { state, runAction } = useServerAction()
const isFavorite = computed(() => favoriteSubjectIds.value.has(props.subjectId))
const description = computed(() => {
  if (state.value.status === 'failed') {
    return state.value.message
  }
  return isFavorite.value ? translate('Remove from favorites') : translate('Add to favorites')
})
</script>

<template>
  <button
    type="button"
    class="icon-button text-2xl leading-none"
    :class="{ 'text-highlight!': isFavorite, 'text-error!': state.status === 'failed' }"
    :aria-label="description"
    :title="description"
    :aria-pressed="isFavorite"
    @click="runAction(() => toggleFavorite(subjectId))"
  >
    {{ isFavorite ? '★' : '☆' }}
  </button>
</template>
