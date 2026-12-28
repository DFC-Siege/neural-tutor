<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import SpeakButton from '../speech/SpeakButton.vue'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { useKeyboardShortcuts } from '../user_interface/keyboard_shortcuts'
import {
  chooseExtraRound,
  findSpokenFront,
  isDue,
  reviewCard,
  type PracticeCard,
  type Recall,
} from './practice_card'

const props = defineProps<{ cards: PracticeCard[] }>()

const { state, runAction } = useServerAction()
const isAnswerVisible = ref(false)
const dueCards = computed(() => props.cards.filter(isDue))
const extraRound = ref<string[]>([])
const extraCards = computed(() =>
  extraRound.value.flatMap((id) => props.cards.find((card) => card.id === id) ?? []),
)
const currentCard = computed(() => dueCards.value[0] ?? extraCards.value[0])

watch(
  () => currentCard.value?.id,
  () => (isAnswerVisible.value = false),
)
useKeyboardShortcuts({
  ' ': () => (isAnswerVisible.value = true),
  '1': () => answer('forgotten'),
  '2': () => answer('remembered'),
})

function answer(recall: Recall) {
  const card = currentCard.value
  if (card !== undefined && isAnswerVisible.value && state.value.status !== 'running') {
    return dueCards.value.includes(card)
      ? runAction(() => reviewCard(card.id, recall))
      : answerExtraCard(card, recall)
  }
}

function answerExtraCard(card: PracticeCard, recall: Recall) {
  const otherCards = extraRound.value.filter((id) => id !== card.id)
  extraRound.value = recall === 'forgotten' ? [...otherCards, card.id] : otherCards
  isAnswerVisible.value = false
}
</script>

<template>
  <div>
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
    <article
      v-if="currentCard"
      class="grid justify-items-center gap-4 rounded-control border border-border bg-surface p-8 text-center"
    >
      <small class="text-muted">{{
        translate('{count} to go', { count: dueCards.length || extraCards.length })
      }}</small>
      <div class="flex items-center gap-2">
        <span
          class="text-3xl font-bold wrap-anywhere"
          :lang="currentCard.language_code ?? undefined"
        >
          <InlineMarkdown :text="currentCard.front" />
        </span>
        <SpeakButton
          v-if="currentCard.language_code"
          :key="currentCard.id"
          :text="findSpokenFront(currentCard)"
          :language-code="currentCard.language_code"
        />
      </div>
      <template v-if="isAnswerVisible">
        <p class="text-xl"><InlineMarkdown :text="currentCard.back" /></p>
        <p v-if="currentCard.pronunciation" class="text-muted">{{ currentCard.pronunciation }}</p>
        <p v-if="currentCard.example">
          <span :lang="currentCard.language_code ?? undefined">{{ currentCard.example }}</span>
          <SpeakButton
            v-if="currentCard.language_code"
            :text="currentCard.example"
            :language-code="currentCard.language_code"
          />
          <br />
          <span class="text-muted">{{ currentCard.example_translation }}</span>
        </p>
        <div class="flex gap-2">
          <button
            type="button"
            class="button"
            :title="translate('Shortcut: 1')"
            @click="answer('forgotten')"
          >
            {{ translate('I forgot') }}
          </button>
          <button
            type="button"
            class="primary-button"
            :title="translate('Shortcut: 2')"
            @click="answer('remembered')"
          >
            {{ translate('I knew it') }}
          </button>
        </div>
      </template>
      <button
        v-else
        type="button"
        class="primary-button"
        :title="translate('Shortcut: Space')"
        @click="isAnswerVisible = true"
      >
        {{ translate('Show the answer') }}
      </button>
    </article>
    <div v-else class="grid justify-items-start gap-3">
      <p>{{ translate('You are done for now. Cards come back when it is time.') }}</p>
      <button
        v-if="cards.length > 0"
        type="button"
        class="button"
        @click="extraRound = chooseExtraRound(cards)"
      >
        {{ translate('Keep practising') }}
      </button>
      <p class="text-sm text-muted">
        {{ translate('Extra practice does not change when a card comes back.') }}
      </p>
    </div>
  </div>
</template>
