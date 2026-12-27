<script setup lang="ts">
import { translate } from '../../localization/translate'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'

const items = defineModel<string[]>({ required: true })

function moveItem(index: number, distance: 1 | -1) {
  const reorderedItems = [...items.value]
  const [item] = reorderedItems.splice(index, 1)
  if (item !== undefined) {
    reorderedItems.splice(index + distance, 0, item)
    items.value = reorderedItems
  }
}
</script>

<template>
  <ol class="grid gap-2">
    <li
      v-for="(item, index) in items"
      :key="item"
      class="flex items-center gap-2 rounded-control border border-border bg-surface px-control-x py-1"
    >
      <span class="text-muted">{{ index + 1 }}</span>
      <InlineMarkdown class="flex-1" :text="item" />
      <button
        type="button"
        class="icon-button"
        :aria-label="translate('Move {name} up', { name: item })"
        :disabled="index === 0"
        @click="moveItem(index, -1)"
      >
        ↑
      </button>
      <button
        type="button"
        class="icon-button"
        :aria-label="translate('Move {name} down', { name: item })"
        :disabled="index === items.length - 1"
        @click="moveItem(index, 1)"
      >
        ↓
      </button>
    </li>
  </ol>
</template>
