<script setup lang="ts">
import { renderInlineMarkdown } from './markdown'

defineProps<{ text: string }>()
</script>

<template>
  <span class="wrap-anywhere" v-html="renderInlineMarkdown(text)"></span>
</template>
