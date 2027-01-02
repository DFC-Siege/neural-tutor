<script setup lang="ts">
import { computed, ref } from 'vue'
import { translate } from '../localization/translate'
import type { RelatedSubject } from '../knowledge_graph/knowledge_overview'
import LessonView from './LessonView.vue'
import ChapterView from './plan/ChapterView.vue'
import PlanForm from './plan/PlanForm.vue'
import PlanView from './plan/PlanView.vue'
import RelatedSubjectList from './RelatedSubjectList.vue'
import { introduceSubject, type SubjectDetails } from './subject'

const props = defineProps<{
  subject: SubjectDetails
  chapterId: string | undefined
  isVisible: boolean
  relatedSubjects: RelatedSubject[]
  reloadSubject: () => Promise<void>
}>()
defineEmits<{ delete: [] }>()

const isPlanning = ref(false)
const chapter = computed(() =>
  props.subject.plan?.chapters.find(({ id }) => id === props.chapterId),
)
const inquiriesOutsidePlan = computed(() =>
  props.subject.inquiries.filter(({ chapter_id }) => chapter_id === null),
)

async function finishPlanning() {
  await props.reloadSubject()
  isPlanning.value = false
}

async function introduce(cancellation: AbortSignal) {
  const { new_lesson } = await introduceSubject(
    props.subject.title,
    'teach_separately',
    [],
    cancellation,
  )
  return new_lesson
}
</script>

<template>
  <ChapterView
    v-if="subject.plan && chapter"
    :subject="subject"
    :plan="subject.plan"
    :chapter="chapter"
    :is-visible="isVisible"
    :reload-subject="reloadSubject"
  />
  <div v-else class="flex flex-1 flex-col">
    <div class="page">
      <PlanView
        v-if="subject.plan"
        :subject-id="subject.id"
        :subject-title="subject.title"
        :plan="subject.plan"
        :reload-subject="reloadSubject"
      />
      <PlanForm
        v-else-if="isPlanning"
        :subject-id="subject.id"
        current-wish=""
        @planned="finishPlanning"
        @close="isPlanning = false"
      />
      <button v-else type="button" class="button" @click="isPlanning = true">
        {{ translate('Make a learning plan') }}
      </button>
    </div>
    <LessonView
      v-if="subject.plan === null || inquiriesOutsidePlan.length > 0"
      :subject-id="subject.id"
      :inquiries="inquiriesOutsidePlan"
      :is-visible="isVisible"
      :opens-at-last-part="subject.plan === null"
      :reload-subject="reloadSubject"
      :start-label="translate('Just explain it')"
      :start="introduce"
    >
      <template #introduction>
        <h2 v-if="subject.plan" class="section-title mb-4">{{ translate('Outside the plan') }}</h2>
        <p v-else-if="inquiriesOutsidePlan.length === 0">{{ subject.summary }}</p>
      </template>
      <RelatedSubjectList :related-subjects="relatedSubjects" :suggestions="subject.suggestions" />
      <button type="button" class="icon-button text-sm" @click="$emit('delete')">
        {{ translate('Delete this subject') }}
      </button>
    </LessonView>
    <div v-else class="page">
      <RelatedSubjectList :related-subjects="relatedSubjects" :suggestions="subject.suggestions" />
      <button type="button" class="icon-button text-sm" @click="$emit('delete')">
        {{ translate('Delete this subject') }}
      </button>
    </div>
  </div>
</template>
