<script setup lang="ts">
import { computed } from 'vue'
import { knowledgeOverview } from '../knowledge_graph/knowledge_overview'
import { translate } from '../localization/translate'

const props = defineProps<{ taughtSubjectId: string }>()

const taughtSubject = computed(() =>
  knowledgeOverview.value?.subjects.find(({ id }) => id === props.taughtSubjectId),
)
</script>

<template>
  <div v-if="taughtSubject" class="sticky top-0 z-10 border-b border-border bg-surface">
    <p class="mx-auto flex max-w-reading flex-wrap gap-x-3 px-content py-2 text-sm">
      {{ translate('You learn “{title}” here.', { title: taughtSubject.title }) }}
      <RouterLink
        class="text-link"
        :to="{
          name: 'subject',
          params: { subjectId: taughtSubject.id },
          query: { approach: 'separate' },
        }"
      >
        {{ translate('Learn this separately') }}
      </RouterLink>
    </p>
  </div>
</template>
