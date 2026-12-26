<script setup lang="ts">
import type { Citation } from './source'

defineProps<{ citations: Citation[] }>()
</script>

<template>
  <ul v-if="citations.length > 0" class="my-2 grid gap-1 text-sm text-muted">
    <li v-for="citation in citations" :key="`${citation.number}-${citation.quote}`">
      [{{ citation.number }}]
      <a
        v-if="citation.source_origin.kind !== 'text'"
        class="text-link"
        :href="citation.source_origin.url"
        target="_blank"
        rel="noreferrer"
        >{{ citation.source_title }}</a
      >
      <template v-else>{{ citation.source_title }}</template>
      <q class="ml-1 italic">{{ citation.quote }}</q>
    </li>
  </ul>
</template>
