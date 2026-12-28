<script setup lang="ts">
import { computed, nextTick, ref, useTemplateRef, watch } from 'vue'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useKeyboardShortcuts } from '../user_interface/keyboard_shortcuts'
import { isDue, orderExtraCards, reviewCard, type PracticeCard, type Recall } from './practice_card'
import type { PracticeWay } from './practice_choice'
import PracticeCardFace from './PracticeCardFace.vue'
import { continueRound, keepCards, orderDueCards, startRound } from './practice_round'

const props = defineProps<{ cards: PracticeCard[]; way: PracticeWay; dueCardsElsewhere: number }>()
defineEmits<{ everythingChosen: [] }>()

const { state, runAction } = useServerAction()
const dueCards = computed(() => props.cards.filter(isDue))
const round = ref(startRound('due', orderDueCards(dueCards.value)))
const answerCount = ref(0)
const cardFace = useTemplateRef<InstanceType<typeof PracticeCardFace>>('cardFace')
const remainingCards = computed(() =>
  round.value.steps.flat().flatMap((id) => props.cards.find((card) => card.id === id) ?? []),
)
const currentCard = computed(() => remainingCards.value[0])

useKeyboardShortcuts({
  ' ': () => cardFace.value?.showAnswer(),
  '1': () => cardFace.value?.answer('forgotten'),
  '2': () => cardFace.value?.answer('remembered'),
})
watch([dueCards, currentCard], () => {
  if (currentCard.value === undefined && dueCards.value.length > 0) {
    round.value = startRound('due', orderDueCards(dueCards.value))
  }
})
watch(
  () => props.way,
  () => cardFace.value?.focusAnswerField(),
  { flush: 'post' },
)

async function answer({ id }: PracticeCard, recall: Recall) {
  const changesSchedule = round.value.kind === 'due' && !round.value.forgottenCards.includes(id)
  if (changesSchedule && (await runAction(() => reviewCard(id, recall))) !== 'succeeded') {
    return
  }
  round.value = continueRound(keepCards(round.value, props.cards), id, recall)
  answerCount.value += 1
  await nextTick()
  cardFace.value?.focusAnswerField()
}
</script>

<template>
  <div>
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
    <article
      v-if="currentCard"
      class="grid gap-4 rounded-control border border-border bg-surface p-8 text-center"
    >
      <small class="text-muted">
        {{ translate('{count} to go', { count: remainingCards.length }) }}
      </small>
      <PracticeCardFace
        ref="cardFace"
        :key="`${answerCount} ${way} ${currentCard.id}`"
        :card="currentCard"
        :way="way"
        :is-saving="state.status === 'running'"
        @answered="answer(currentCard, $event)"
      />
    </article>
    <div v-else class="grid justify-items-start gap-3">
      <template v-if="dueCardsElsewhere > 0">
        <p>
          {{ translate('Cards to review in other groups: {count}', { count: dueCardsElsewhere }) }}
        </p>
        <button type="button" class="primary-button" @click="$emit('everythingChosen')">
          {{ translate('Practise everything') }}
        </button>
      </template>
      <p>{{ translate('You are done for now. Cards come back when it is time.') }}</p>
      <button
        v-if="cards.length > 0"
        type="button"
        class="button"
        @click="round = startRound('extra', orderExtraCards(cards))"
      >
        {{ translate('Keep practising') }}
      </button>
      <p class="text-sm text-muted">
        {{ translate('Extra practice does not change when a card comes back.') }}
      </p>
    </div>
  </div>
</template>
