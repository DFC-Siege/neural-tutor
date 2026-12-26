<script setup lang="ts">
import type { RelatedSubject } from '../knowledge_graph/knowledge_overview'

defineProps<{ relatedSubjects: RelatedSubject[] }>()
</script>

<template>
  <section v-if="relatedSubjects.length > 0" class="my-4">
    <h3 class="text-lg font-bold">Continue with</h3>
    <ul class="my-3 grid gap-3">
      <li
        v-for="{ subject, relation } in relatedSubjects"
        :key="`${relation}-${subject.id}`"
        class="grid justify-items-start"
      >
        <small class="text-muted">{{ relation }}</small>
        <RouterLink
          class="text-link"
          :to="{ name: 'knowledge_graph', params: { subjectId: subject.id } }"
        >
          {{ subject.title }}
        </RouterLink>
        <span>{{ subject.summary }}</span>
      </li>
    </ul>
  </section>
</template>
