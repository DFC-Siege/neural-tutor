<script setup lang="ts">
import { computed, ref } from 'vue'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'

const props = defineProps<{ items: string[]; matches: string[] }>()
const chosenMatches = defineModel<(string | undefined)[]>({ required: true })

const activeIndex = ref(Math.max(0, chosenMatches.value.indexOf(undefined)))
const unusedMatches = computed(() =>
  props.matches.filter((match) => !chosenMatches.value.includes(match)),
)

function chooseMatch(match: string) {
  const updatedMatches = props.items.map((_, index) =>
    index === activeIndex.value ? match : chosenMatches.value[index],
  )
  const nextIndex = updatedMatches.indexOf(undefined)
  chosenMatches.value = updatedMatches
  activeIndex.value = nextIndex === -1 ? activeIndex.value : nextIndex
}

function selectItem(selectedIndex: number) {
  activeIndex.value = selectedIndex
  chosenMatches.value = props.items.map((_, index) =>
    index === selectedIndex ? undefined : chosenMatches.value[index],
  )
}
</script>

<template>
  <div class="grid gap-3">
    <button
      v-for="(item, index) in items"
      :key="index"
      type="button"
      class="grid cursor-pointer grid-cols-2 gap-4 rounded-control border bg-surface px-control-x py-control-y text-left disabled:cursor-default"
      :class="index === activeIndex && unusedMatches.length > 0 ? 'border-accent' : 'border-border'"
      @click="selectItem(index)"
    >
      <InlineMarkdown class="font-semibold" :text="item" />
      <InlineMarkdown v-if="chosenMatches[index]" :text="chosenMatches[index]" />
      <span v-else class="text-muted">…</span>
    </button>
    <div v-if="unusedMatches.length > 0" class="flex flex-wrap gap-2">
      <button
        v-for="match in unusedMatches"
        :key="match"
        type="button"
        class="button"
        @click="chooseMatch(match)"
      >
        <InlineMarkdown :text="match" />
      </button>
    </div>
  </div>
</template>
