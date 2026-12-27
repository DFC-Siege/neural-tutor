<script setup lang="ts">
import { translate } from '../localization/translate'
import type { RelatedSubject } from '../knowledge_graph/knowledge_overview'

defineProps<{ relatedSubjects: RelatedSubject[] }>()
</script>

<template>
  <section v-if="relatedSubjects.length > 0" class="my-4">
    <h2 class="section-title">{{ translate('Continue with') }}</h2>
    <ul class="my-3 grid gap-4 sm:grid-cols-2">
      <li
        v-for="{ subject, relation } in relatedSubjects"
        :key="`${relation}-${subject.id}`"
        class="grid content-start justify-items-start"
      >
        <small class="text-muted">{{ translate(relation) }}</small>
        <RouterLink class="text-link" :to="{ name: 'subject', params: { subjectId: subject.id } }">
          {{ subject.title }}
        </RouterLink>
        <span class="text-sm">{{ subject.summary }}</span>
      </li>
    </ul>
  </section>
</template>
