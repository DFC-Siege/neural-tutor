<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted } from 'vue'
import { translate } from '../localization/translate'
import {
  findSuitableConnections,
  languageModels,
  reloadLanguageModels,
} from '../language_models/language_model_connection'
import { ReadableError } from '../server/request'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { searchSources, type SourcePurpose } from './source'

const props = defineProps<{ subjectId: string }>()
const emit = defineEmits<{ found: [] }>()

const { state, runAction, cancelAction } = useServerAction()
const { state: loadingState, runAction: runLoading } = useServerAction()
const canSearch = computed(() =>
  findSuitableConnections('web_search').some(
    ({ id }) => id === languageModels.value?.web_search_id,
  ),
)

onMounted(() => runLoading(reloadLanguageModels))
onBeforeUnmount(cancelAction)

function search(purpose: SourcePurpose) {
  return runAction(async (cancellation) => {
    const { found_count } = await searchSources(props.subjectId, purpose, cancellation)
    if (found_count === 0) {
      throw new ReadableError(translate('No readable pages were found'))
    }
    emit('found')
  })
}
</script>

<template>
  <div class="grid gap-3">
    <div v-if="canSearch" class="flex flex-wrap gap-2">
      <button
        type="button"
        class="button"
        :disabled="state.status === 'running'"
        @click="search('explanation')"
      >
        {{ translate('Find pages on the web') }}
      </button>
      <button
        type="button"
        class="button"
        :disabled="state.status === 'running'"
        @click="search('practice_test')"
      >
        {{ translate('Find published tests') }}
      </button>
    </div>
    <p v-else-if="loadingState.status === 'idle'" class="text-sm text-muted">
      <RouterLink class="text-link" :to="{ name: 'settings' }">{{
        translate('Choose a model that searches')
      }}</RouterLink>
      {{ translate('to find pages and published tests on the web.') }}
    </p>
    <ActionFeedback
      :state="state"
      :running-message="translate('Searching the web…')"
      :cancel="cancelAction"
    />
  </div>
</template>
