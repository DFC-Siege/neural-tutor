<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate } from '../localization/translate'
import { groupCards, isDue, type PracticeCard } from './practice_card'
import PracticeCardList from './PracticeCardList.vue'
import PracticeSession from './PracticeSession.vue'

const props = defineProps<{ cards: PracticeCard[] }>()

const selectedCategory = ref<string>()
const cardsByCategory = computed(() => groupCards(props.cards))
const selectedCards = computed(() => {
  const category = selectedCategory.value
  return (category === undefined ? undefined : cardsByCategory.value.get(category)) ?? props.cards
})
const choices = computed(() => [
  { category: undefined, label: translate('Everything'), cards: props.cards },
  ...[...cardsByCategory.value].map(([category, cards]) => ({
    category,
    label: category || translate('Other'),
    cards,
  })),
])
</script>

<template>
  <div class="grid gap-4">
    <div v-if="cardsByCategory.size > 1" class="flex flex-wrap gap-2">
      <button
        v-for="({ category, label, cards: cardsOfChoice }, index) in choices"
        :key="index"
        type="button"
        class="button aria-pressed:border-accent aria-pressed:text-accent"
        :aria-pressed="category === selectedCategory"
        @click="selectedCategory = category"
      >
        {{ label }} <small class="text-muted">{{ cardsOfChoice.filter(isDue).length }}</small>
      </button>
    </div>
    <PracticeSession :cards="selectedCards" />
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
          {{ category || translate('Other') }}
        </h3>
        <PracticeCardList :cards="cardsOfCategory" />
      </section>
    </details>
  </div>
</template>
