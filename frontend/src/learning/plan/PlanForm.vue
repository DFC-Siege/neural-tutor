<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { translate } from '../../localization/translate'
import LanguageModelPicker from '../../language_models/LanguageModelPicker.vue'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import { changePlan } from './learning_plan'
import WishField from './WishField.vue'

const props = defineProps<{ subjectId: string; currentWish: string }>()
const emit = defineEmits<{ planned: []; close: [] }>()

const { state, runAction, cancelAction } = useServerAction()
const wish = ref(props.currentWish)

onBeforeUnmount(cancelAction)

function submit() {
  return runAction(async (cancellation) => {
    await changePlan(props.subjectId, wish.value, cancellation)
    emit('planned')
  })
}
</script>

<template>
  <form class="grid gap-3" @submit.prevent="submit">
    <fieldset class="grid gap-3" :disabled="state.status === 'running'">
      <WishField v-model="wish" />
      <p class="text-sm text-muted">
        {{ translate('Chapters you opened stay. The others are planned again.') }}
      </p>
      <LanguageModelPicker :is-disabled="state.status === 'running'" />
      <div v-if="state.status !== 'running'" class="flex gap-2">
        <button type="submit" class="primary-button">{{ translate('Make the plan') }}</button>
        <button type="button" class="button" @click="$emit('close')">
          {{ translate('Cancel') }}
        </button>
      </div>
    </fieldset>
    <ActionFeedback
      :state="state"
      :running-message="translate('Looking at how this is best taught…')"
      :cancel="cancelAction"
    />
  </form>
</template>
