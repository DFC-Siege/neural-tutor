<script setup lang="ts">
import { computed, nextTick, onMounted, ref, useTemplateRef } from 'vue'
import { useRoute } from 'vue-router'
import { bookmarks } from '../annotations/bookmarks/bookmark'
import { describeMarkId } from '../annotations/bookmarks/highlight_marks'
import type { RelatedSubject } from '../knowledge_graph/knowledge_overview'
import { loadMedia, type MediaItem } from '../media/media'
import MediaGallery from '../media/MediaGallery.vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useKeyboardShortcuts } from '../user_interface/keyboard_shortcuts'
import InquiryItem from './inquiries/InquiryItem.vue'
import { WHY_QUESTION } from './inquiries/inquiry'
import { orderInquiriesByChain } from './inquiries/inquiry_tree'
import QuestionForm from './inquiries/QuestionForm.vue'
import RelatedSubjectList from './RelatedSubjectList.vue'
import { askAboutSubject, introduceSubject, type SubjectDetails } from './subject'

const props = defineProps<{
  subject: SubjectDetails
  isVisible: boolean
  relatedSubjects: RelatedSubject[]
  reloadSubject: () => Promise<void>
}>()
defineEmits<{ delete: [] }>()

const route = useRoute()
const { state, runAction, cancelAction } = useServerAction()
const { state: mediaState, runAction: runMediaAction } = useServerAction()
const media = ref<MediaItem[]>([])
const questionForm = useTemplateRef('questionForm')
const orderedInquiries = computed(() => orderInquiriesByChain(props.subject.inquiries))
const selectedInquiryId = ref(orderedInquiries.value.at(-1)?.inquiry.id ?? null)

onMounted(async () => {
  await runMediaAction(reloadMedia)
  const linkedBookmark = bookmarks.value.find(({ id }) => route.hash === `#${describeMarkId(id)}`)
  if (linkedBookmark !== undefined) {
    selectedInquiryId.value = linkedBookmark.inquiry_id
    await scrollTo(describeMarkId(linkedBookmark.id), 'center')
  }
})

useKeyboardShortcuts({
  w: whenVisible(askWhy),
  q: whenVisible(() => questionForm.value?.focus()),
  j: whenVisible(() => selectNeighbor(1)),
  k: whenVisible(() => selectNeighbor(-1)),
})

function whenVisible(action: () => void) {
  return () => {
    if (props.isVisible) {
      action()
    }
  }
}

async function reloadMedia() {
  media.value = await loadMedia(props.subject.id)
}

function askWhy() {
  if (selectedInquiryId.value !== null) {
    askQuestion(WHY_QUESTION)
  }
}

function askQuestion(question: string) {
  const parentInquiryId = selectedInquiryId.value
  return runAction(async (cancellation) => {
    const { inquiry_id } = await askAboutSubject(
      props.subject.id,
      question,
      parentInquiryId,
      cancellation,
    )
    await props.reloadSubject()
    await showInquiry(inquiry_id)
  })
}

function startExploring() {
  return runAction(async (cancellation) => {
    await introduceSubject(props.subject.title, cancellation)
    await props.reloadSubject()
    selectedInquiryId.value = orderedInquiries.value.at(-1)?.inquiry.id ?? null
  })
}

function selectNeighbor(offset: number) {
  const currentIndex = orderedInquiries.value.findIndex(
    ({ inquiry }) => inquiry.id === selectedInquiryId.value,
  )
  const neighbor = orderedInquiries.value[currentIndex + offset]
  if (neighbor !== undefined) {
    showInquiry(neighbor.inquiry.id)
  }
}

async function showInquiry(inquiryId: string) {
  selectedInquiryId.value = inquiryId
  await scrollTo(inquiryId, 'start')
}

async function scrollTo(elementId: string, block: ScrollLogicalPosition) {
  await nextTick()
  document.getElementById(elementId)?.scrollIntoView({ block, behavior: 'smooth' })
}
</script>

<template>
  <div class="flex flex-1 flex-col">
    <div class="page flex-1">
      <ActionFeedback v-if="mediaState.status === 'failed'" :state="mediaState" running-message="" />
      <p v-if="orderedInquiries.length === 0">{{ subject.summary }}</p>
      <InquiryItem
        v-for="{ inquiry, level } in orderedInquiries"
        :key="inquiry.id"
        :inquiry="inquiry"
        :level="level"
        :is-selected="inquiry.id === selectedInquiryId"
        @select="selectedInquiryId = inquiry.id"
      >
        <MediaGallery
          :inquiry-id="inquiry.id"
          :media="media.filter(({ inquiry_id }) => inquiry_id === inquiry.id)"
          :reload-media="reloadMedia"
        />
      </InquiryItem>
      <RelatedSubjectList :related-subjects="relatedSubjects" />
      <button type="button" class="icon-button text-sm" @click="$emit('delete')">
        Delete this subject
      </button>
    </div>

    <footer class="sticky bottom-0 border-t border-border bg-surface">
      <div class="mx-auto grid max-w-reading gap-2 px-content py-bar-y">
        <ActionFeedback :state="state" running-message="Thinking…" :cancel="cancelAction" />
        <QuestionForm
          v-if="orderedInquiries.length > 0"
          ref="questionForm"
          :is-disabled="state.status === 'running'"
          :ask-question="askQuestion"
        />
        <button
          v-else
          type="button"
          class="primary-button"
          :disabled="state.status === 'running'"
          @click="startExploring"
        >
          Teach me this
        </button>
      </div>
    </footer>
  </div>
</template>
