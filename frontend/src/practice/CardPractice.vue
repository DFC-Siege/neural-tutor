<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate, type TranslationKey } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import GroupChoice from './GroupChoice.vue'
import {
  groupCards,
  isDue,
  makeGroups,
  practiceCards,
  splitCategory,
  type PracticeCard,
} from './practice_card'
import { practiceWays, usePracticeChoice, type PracticeWay } from './practice_choice'
import PracticeCardList from './PracticeCardList.vue'
import PracticeSession from './PracticeSession.vue'

const fewestCardsToGroup = 8

const props = defineProps<{ subjectId: string; cards: PracticeCard[] }>()

const wayNames: Record<PracticeWay, TranslationKey> = {
  recognize: 'Recognise',
  recall: 'Recall',
  type: 'Type',
}

const { choice, problem, change } = usePracticeChoice(props.subjectId)
const { state, runAction, cancelAction } = useServerAction()
const sessionNumber = ref(0)
const cardsByCategory = computed(() => groupCards(props.cards))
const selectedCategories = computed(() =>
  (choice.value?.categories ?? []).filter((category) => cardsByCategory.value.has(category)),
)
const selectedCards = computed(() =>
  selectedCategories.value.length === 0
    ? props.cards
    : props.cards.filter(({ category }) => selectedCategories.value.includes(category)),
)
const dueCardsElsewhere = computed(
  () => props.cards.filter(isDue).length - selectedCards.value.filter(isDue).length,
)
const canMakeGroups = computed(
  () =>
    props.cards.filter(({ category }) => splitCategory(category).group === undefined).length >=
    fewestCardsToGroup,
)

function chooseCategories(categories: string[]) {
  if (choice.value !== undefined) {
    change({ ...choice.value, categories })
    sessionNumber.value += 1
  }
}

async function makeSmallerGroups(cancellation: AbortSignal) {
  const hasSelection = selectedCategories.value.length > 0
  const selectedIds = new Set(selectedCards.value.map(({ id }) => id))
  try {
    await makeGroups(props.subjectId, cancellation)
  } finally {
    if (hasSelection && choice.value !== undefined) {
      const cards = practiceCards.value.filter(({ id }) => selectedIds.has(id))
      change({ ...choice.value, categories: [...groupCards(cards).keys()] })
    }
  }
}
</script>

<template>
  <div class="grid gap-4">
    <p v-if="problem" class="text-error" role="alert">{{ problem }}</p>
    <template v-if="choice">
      <div
        class="flex flex-wrap gap-2"
        role="group"
        :aria-label="translate('How do you want to practise?')"
      >
        <button
          v-for="way in practiceWays"
          :key="way"
          type="button"
          class="button aria-pressed:border-accent aria-pressed:text-accent"
          :aria-pressed="way === choice.way"
          @click="change({ ...choice, way })"
        >
          {{ translate(wayNames[way]) }}
        </button>
      </div>
      <GroupChoice
        v-if="cardsByCategory.size > 1"
        :cards="cards"
        :model-value="selectedCategories"
        @update:model-value="chooseCategories"
      />
      <button
        v-if="canMakeGroups && state.status !== 'running'"
        type="button"
        class="button justify-self-start"
        @click="runAction(makeSmallerGroups)"
      >
        {{ translate('Make smaller groups') }}
      </button>
      <ActionFeedback
        :state="state"
        :running-message="translate('Making groups…')"
        :cancel="cancelAction"
      />
      <PracticeSession
        :key="sessionNumber"
        :cards="selectedCards"
        :way="choice.way"
        :due-cards-elsewhere="dueCardsElsewhere"
        @everything-chosen="chooseCategories([])"
      />
    </template>
    <details>
      <summary class="cursor-pointer text-muted">
        {{ translate('All cards ({count})', { count: selectedCards.length }) }}
      </summary>
      <section
        v-for="[category, cardsOfCategory] in groupCards(selectedCards)"
        :key="category"
        class="mt-6 grid gap-3"
      >
        <h3 v-if="cardsByCategory.size > 1" class="font-semibold">
          {{ category.replace(' > ', ' › ') || translate('Other') }}
        </h3>
        <PracticeCardList :cards="cardsOfCategory" />
      </section>
    </details>
  </div>
</template>
