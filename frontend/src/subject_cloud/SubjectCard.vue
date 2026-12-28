<script setup lang="ts">
import { translate } from '../localization/translate'
import type { CloudSubject, CloudTopic } from './map/subject_map'

defineProps<{ subject: CloudSubject; topicColors: (topic: CloudTopic) => string }>()
defineEmits<{
  selectTopic: [topic: CloudTopic]
  selectSubject: [subject: CloudSubject]
  close: []
}>()
</script>

<template>
  <section
    class="absolute inset-x-3 bottom-16 grid max-h-[45%] gap-3 overflow-y-auto rounded-control border border-border bg-surface p-4 md:inset-x-auto md:top-16 md:right-3 md:bottom-auto md:max-h-[calc(100%-8rem)] md:w-popup md:max-w-[45%]"
  >
    <div class="flex items-start justify-between gap-2">
      <h2 class="text-xl font-semibold wrap-anywhere">{{ subject.overview.title }}</h2>
      <button
        type="button"
        class="icon-button"
        :aria-label="translate('Close')"
        @click="$emit('close')"
      >
        ✕
      </button>
    </div>
    <p class="text-muted">{{ subject.overview.summary }}</p>
    <div class="flex flex-wrap gap-2">
      <button
        v-for="topic in subject.topics"
        :key="topic.id"
        type="button"
        class="flex cursor-pointer items-center gap-2 rounded-control border border-border px-3 py-1 text-sm hover:bg-background"
        @click="$emit('selectTopic', topic)"
      >
        <span
          class="size-2.5 shrink-0 rounded-full"
          :style="{ background: topicColors(topic) }"
          aria-hidden="true"
        ></span>
        {{ topic.name }}
      </button>
    </div>
    <RouterLink
      class="primary-button justify-self-start"
      :to="{ name: 'subject', params: { subjectId: subject.id } }"
    >
      {{ translate('Open subject') }}
    </RouterLink>
    <div v-if="subject.neighbors.size > 0" class="grid justify-items-start gap-1">
      <h3 class="text-sm text-muted">{{ translate('Connected with') }}</h3>
      <button
        v-for="neighbor in subject.neighbors.keys()"
        :key="neighbor.id"
        type="button"
        class="text-link cursor-pointer text-left"
        @click="$emit('selectSubject', neighbor)"
      >
        {{ neighbor.overview.title }}
      </button>
    </div>
  </section>
</template>
