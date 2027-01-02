<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import { translate, type TranslationKey } from '../../localization/translate'
import LanguageModelPicker from '../../language_models/LanguageModelPicker.vue'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import {
  extendPlan,
  startNextPlan,
  suggestNextDirections,
  type NextDirection,
} from './continuation'
import type { LearningPlan } from './learning_plan'

const props = defineProps<{ subjectId: string; subjectTitle: string; plan: LearningPlan }>()
const emit = defineEmits<{ extended: []; started: [subjectId: string]; close: [] }>()

type Destination = 'this_plan' | 'new_plan'

const destinationLabels: Record<Destination, TranslationKey> = {
  this_plan: 'Add it to this plan',
  new_plan: 'Start a new plan',
}
const destinationDescriptions: Record<Destination, TranslationKey> = {
  this_plan: 'All chapters stay, and new ones are added after them.',
  new_plan: 'The new plan builds on what you learned here, and both subjects are connected.',
}

const { state: planning, runAction: runPlanning, cancelAction: cancelPlanning } = useServerAction()
const {
  state: suggesting,
  runAction: runSuggesting,
  cancelAction: cancelSuggesting,
} = useServerAction()
const title = ref('')
const destination = ref<Destination>('this_plan')
const directions = ref<NextDirection[]>([])
const isBusy = computed(
  () => planning.value.status === 'running' || suggesting.value.status === 'running',
)

onBeforeUnmount(() => {
  cancelPlanning()
  cancelSuggesting()
})

function suggest() {
  return runSuggesting(async (cancellation) => {
    directions.value = await suggestNextDirections(props.subjectId, cancellation)
  })
}

function submit() {
  return runPlanning(async (cancellation) => {
    if (destination.value === 'this_plan') {
      await extendPlan(props.subjectId, title.value, props.plan, cancellation)
      emit('extended')
      return
    }
    const earlierSubject = { id: props.subjectId, title: props.subjectTitle }
    const { subject_id } = await startNextPlan(
      earlierSubject,
      title.value,
      props.plan,
      cancellation,
    )
    emit('started', subject_id)
  })
}
</script>

<template>
  <form class="grid gap-4" @submit.prevent="submit">
    <fieldset class="grid gap-4" :disabled="isBusy">
      <label class="field-label">
        <span>{{ translate('What do you want to learn next?') }}</span>
        <input v-model="title" class="text-field" maxlength="200" required />
      </label>
      <ul v-if="directions.length > 0" class="grid gap-3">
        <li v-for="direction in directions" :key="direction.title" class="grid justify-items-start">
          <button
            type="button"
            class="text-link text-left"
            :aria-pressed="title === direction.title"
            @click="title = direction.title"
          >
            {{ direction.title }}
          </button>
          <span class="text-sm text-muted">{{ direction.reason }}</span>
        </li>
      </ul>
      <button v-else type="button" class="button justify-self-start" @click="suggest">
        {{ translate('Suggest what could come next') }}
      </button>
    </fieldset>
    <ActionFeedback
      :state="suggesting"
      :running-message="translate('Looking for what fits what you learned…')"
      :cancel="cancelSuggesting"
    />
    <fieldset class="grid gap-3" :disabled="isBusy">
      <legend class="sr-only">{{ translate('Where to continue') }}</legend>
      <label v-for="(label, value) in destinationLabels" :key="value" class="flex gap-2">
        <input
          v-model="destination"
          type="radio"
          :value="value"
          class="mt-1 self-start accent-accent"
        />
        <span class="grid">
          {{ translate(label) }}
          <small class="text-muted">{{ translate(destinationDescriptions[value]) }}</small>
        </span>
      </label>
      <LanguageModelPicker :is-disabled="isBusy" />
      <div v-if="planning.status !== 'running'" class="flex gap-2">
        <button type="submit" class="primary-button">{{ translate('Make the plan') }}</button>
        <button type="button" class="button" @click="$emit('close')">
          {{ translate('Cancel') }}
        </button>
      </div>
    </fieldset>
    <ActionFeedback
      :state="planning"
      :running-message="translate('Looking at how this is best taught…')"
      :cancel="cancelPlanning"
    />
  </form>
</template>
