<script setup lang="ts">
import type { RelatedSubject } from '../knowledge_graph/knowledge_overview'

defineProps<{ relatedSubjects: RelatedSubject[] }>()
</script>

<template>
  <section v-if="relatedSubjects.length > 0">
    <h3>Continue with</h3>
    <ul>
      <li v-for="{ subject, relation } in relatedSubjects" :key="`${relation}-${subject.id}`">
        <small>{{ relation }}</small>
        <RouterLink :to="{ name: 'knowledge_graph', params: { subjectId: subject.id } }">
          {{ subject.title }}
        </RouterLink>
        <span>{{ subject.summary }}</span>
      </li>
    </ul>
  </section>
</template>

<style scoped>
ul {
  display: grid;
  gap: 0.75rem;
  padding: 0;
  list-style: none;
}

li {
  display: grid;
}
</style>
