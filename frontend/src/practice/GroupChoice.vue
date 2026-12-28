<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import { groupCards, isDue, splitCategory, type PracticeCard } from './practice_card'

const props = defineProps<{ cards: PracticeCard[] }>()
const selectedCategories = defineModel<string[]>({ required: true })

const kinds = computed(() => {
  const choices = [...groupCards(props.cards)].map(([category, cards]) => ({
    category,
    ...splitCategory(category),
    dueCount: cards.filter(isDue).length,
  }))
  return [...new Set(choices.map(({ kind }) => kind))].map((kind) => ({
    kind,
    choices: choices.filter((choice) => choice.kind === kind),
  }))
})
const selection = computed(() =>
  selectedCategories.value.length === 0
    ? translate('Everything')
    : selectedCategories.value
        .map((category) => splitCategory(category).group ?? describeKind(category))
        .join(', '),
)

function describeKind(kind: string) {
  return kind || translate('Other')
}

function toggle(category: string) {
  selectedCategories.value = selectedCategories.value.includes(category)
    ? selectedCategories.value.filter((selected) => selected !== category)
    : [...selectedCategories.value, category]
}
</script>

<template>
  <details class="rounded-control border border-border px-control-x py-control-y">
    <summary class="cursor-pointer wrap-anywhere">
      {{ translate('Groups: {groups}', { groups: selection }) }}
    </summary>
    <div class="my-3 grid gap-4">
      <button
        type="button"
        class="button justify-self-start aria-pressed:border-accent aria-pressed:text-accent"
        :aria-pressed="selectedCategories.length === 0"
        @click="selectedCategories = []"
      >
        {{ translate('Everything') }}
      </button>
      <fieldset v-for="{ kind, choices } in kinds" :key="kind">
        <legend class="mb-2 text-sm text-muted">{{ describeKind(kind) }}</legend>
        <div class="flex flex-wrap gap-2">
          <button
            v-for="{ category, group, dueCount } in choices"
            :key="category"
            type="button"
            class="button aria-pressed:border-accent aria-pressed:text-accent"
            :aria-pressed="selectedCategories.includes(category)"
            @click="toggle(category)"
          >
            {{ group ?? describeKind(kind) }} <small class="text-muted">{{ dueCount }}</small>
          </button>
        </div>
      </fieldset>
    </div>
  </details>
</template>
