<script setup lang="ts">
import { computed, nextTick, onMounted, ref, useTemplateRef } from 'vue'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useKeyboardShortcuts } from '../user_interface/keyboard_shortcuts'
import type { RelatedSubject } from '../knowledge_graph/knowledge_overview'
import { useServerAction } from '../server/server_action'
import InquiryItem from './inquiries/InquiryItem.vue'
import { WHY_QUESTION } from './inquiries/inquiry'
import { orderInquiriesByChain } from './inquiries/inquiry_tree'
import QuestionForm from './inquiries/QuestionForm.vue'
import RelatedSubjectList from './RelatedSubjectList.vue'
import {
  askAboutSubject,
  deleteSubject,
  introduceSubject,
  loadSubject,
  type SubjectDetails,
} from './subject'

const props = defineProps<{ subjectId: string; relatedSubjects: RelatedSubject[] }>()
const emit = defineEmits<{ graphChanged: []; close: [] }>()

const { state, runAction } = useServerAction()
const subject = ref<SubjectDetails>()
const selectedInquiryId = ref<string | null>(null)
const questionForm = useTemplateRef('questionForm')
const inquiryList = useTemplateRef('inquiryList')
const orderedInquiries = computed(() => orderInquiriesByChain(subject.value?.inquiries ?? []))

onMounted(() =>
  runAction(async () => {
    await reloadSubject()
    selectedInquiryId.value = orderedInquiries.value.at(-1)?.inquiry.id ?? null
  }),
)

useKeyboardShortcuts({
  w: askWhy,
  q: () => questionForm.value?.focus(),
  j: () => selectNeighbor(1),
  k: () => selectNeighbor(-1),
  Escape: () => emit('close'),
})

async function reloadSubject() {
  subject.value = await loadSubject(props.subjectId)
}

function askWhy() {
  if (selectedInquiryId.value !== null) {
    askQuestion(WHY_QUESTION)
  }
}

function askQuestion(question: string) {
  return runAction(async () => {
    const answer = await askAboutSubject(props.subjectId, question, selectedInquiryId.value)
    await reloadSubject()
    selectInquiry(answer.inquiry_id)
    emit('graphChanged')
  })
}

function startExploring(title: string) {
  return runAction(async () => {
    await introduceSubject(title)
    await reloadSubject()
    selectedInquiryId.value = orderedInquiries.value[0]?.inquiry.id ?? null
    emit('graphChanged')
  })
}

function confirmDeletion(title: string) {
  if (!window.confirm(`Delete "${title}" and everything you asked about it?`)) {
    return
  }
  return runAction(async () => {
    await deleteSubject(props.subjectId)
    emit('graphChanged')
    emit('close')
  })
}

function selectNeighbor(offset: number) {
  const currentIndex = orderedInquiries.value.findIndex(
    ({ inquiry }) => inquiry.id === selectedInquiryId.value,
  )
  const neighbor = orderedInquiries.value[currentIndex + offset]
  if (neighbor !== undefined) {
    selectInquiry(neighbor.inquiry.id)
  }
}

async function selectInquiry(inquiryId: string) {
  selectedInquiryId.value = inquiryId
  await nextTick()
  inquiryList.value?.querySelector('[aria-pressed=true]')?.scrollIntoView({ block: 'nearest' })
}
</script>

<template>
  <aside
    class="absolute inset-0 flex flex-col border-border bg-surface md:relative md:w-panel-share md:max-w-panel md:border-l"
    aria-label="Subject"
  >
    <button
      type="button"
      class="button absolute top-4 right-4"
      aria-label="Close"
      @click="emit('close')"
    >
      ✕
    </button>
    <div v-if="subject" ref="inquiryList" class="flex-1 overflow-y-auto p-content">
      <h2 class="mr-12 text-2xl font-bold">{{ subject.title }}</h2>
      <p class="my-4">{{ subject.summary }}</p>
      <InquiryItem
        v-for="{ inquiry, level } in orderedInquiries"
        :key="inquiry.id"
        :inquiry="inquiry"
        :level="level"
        :is-selected="inquiry.id === selectedInquiryId"
        @select="selectInquiry(inquiry.id)"
      />
      <RelatedSubjectList :related-subjects="relatedSubjects" />
      <button type="button" class="text-link" @click="confirmDeletion(subject.title)">
        Delete subject
      </button>
    </div>
    <footer class="mt-auto grid grid-cols-1 gap-2 border-t border-border px-content py-bar-y">
      <ActionFeedback :state="state" running-message="Thinking…" />
      <QuestionForm
        v-if="orderedInquiries.length > 0"
        ref="questionForm"
        :is-disabled="state.status === 'running'"
        :ask-question="askQuestion"
      />
      <button
        v-else-if="subject"
        type="button"
        class="primary-button"
        :disabled="state.status === 'running'"
        @click="startExploring(subject.title)"
      >
        Explore this subject
      </button>
    </footer>
  </aside>
</template>
