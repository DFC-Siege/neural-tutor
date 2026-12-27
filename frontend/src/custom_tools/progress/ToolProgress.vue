<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../../localization/translate'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import { readProgress, savingProblems, startOver, type ProgressPlace } from './saved_progress'

const props = defineProps<{ place: ProgressPlace }>()
const emit = defineEmits<{ restart: [] }>()

const { state, runAction } = useServerAction()
const hasProgress = computed(() => readProgress(props.place) !== null)
const problem = computed(() => savingProblems.get(props.place))

function confirmStartingOver() {
  if (window.confirm(translate('Start over? What you did in this tool is lost.'))) {
    return runAction(async () => {
      await startOver(props.place)
      emit('restart')
    })
  }
}
</script>

<template>
  <div v-if="hasProgress" class="flex flex-wrap items-center gap-2 text-sm text-muted">
    <span v-if="problem" class="text-error" role="alert">
      {{ translate('Your progress is not saved: {error}', { error: problem }) }}
    </span>
    <span v-else>{{ translate('Your progress is saved.') }}</span>
    <button type="button" class="icon-button" @click="confirmStartingOver">
      {{ translate('Start over') }}
    </button>
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
  </div>
</template>
