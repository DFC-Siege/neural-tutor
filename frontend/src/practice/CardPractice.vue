<script setup lang="ts">
import { computed } from 'vue'
import { translate, type TranslationKey } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import GroupChoice from './GroupChoice.vue'
import { groupCards, makeGroups, splitCategory, type PracticeCard } from './practice_card'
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

const { choice, change } = usePracticeChoice(props.subjectId)
const { state, runAction, cancelAction } = useServerAction()
const cardsByCategory = computed(() => groupCards(props.cards))
const selectedCategories = computed(() =>
  (choice.value?.categories ?? []).filter((category) => cardsByCategory.value.has(category)),
)
const selectedCards = computed(() =>
  selectedCategories.value.length === 0
    ? props.cards
    : props.cards.filter(({ category }) => selectedCategories.value.includes(category)),
)
const canMakeGroups = computed(
  () =>
    props.cards.filter(({ category }) => splitCategory(category).group === undefined).length >=
    fewestCardsToGroup,
)
</script>

<template>
  <div class="grid gap-4">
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
        @update:model-value="change({ ...choice, categories: $event })"
      />
      <button
        v-if="canMakeGroups && state.status !== 'running'"
        type="button"
        class="button justify-self-start"
        @click="runAction((cancellation) => makeGroups(subjectId, cancellation))"
      >
        {{ translate('Make smaller groups') }}
      </button>
      <ActionFeedback
        :state="state"
        :running-message="translate('Making groups…')"
        :cancel="cancelAction"
      />
      <PracticeSession
        :key="selectedCategories.join('\n')"
        :cards="selectedCards"
        :way="choice.way"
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
