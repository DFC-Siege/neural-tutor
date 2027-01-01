<script setup lang="ts">
import { computed, nextTick, onMounted, ref, useTemplateRef, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { translate } from '../localization/translate'
import { findLinkedPassage } from '../annotations/lesson_text/linked_passage'
import type { CustomToolUse } from '../custom_tools/custom_tool'
import CustomToolCard from '../custom_tools/CustomToolCard.vue'
import { useSubjectTools } from '../custom_tools/subject_tools'
import { loadMedia, type MediaItem } from '../media/media'
import MediaGallery from '../media/MediaGallery.vue'
import type { QuestionAttachment } from '../media/attachments/attachment'
import { searchVideosForNewLesson, videoSearches } from '../media/video_search'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useKeyboardShortcuts } from '../user_interface/keyboard_shortcuts'
import InquiryItem from './inquiries/InquiryItem.vue'
import { WHY_QUESTION, describeQuestion, type Inquiry, type NewLesson } from './inquiries/inquiry'
import { listLessonParts } from './inquiries/lesson_parts'
import { setQuestionDrawer } from './inquiries/question_drawer'
import QuestionDrawer from './inquiries/QuestionDrawer.vue'
import QuestionForm from './inquiries/QuestionForm.vue'
import { askAboutSubject } from './subject'

const props = defineProps<{
  subjectId: string
  inquiries: Inquiry[]
  isVisible: boolean
  opensAtLastPart: boolean
  reloadSubject: () => Promise<void>
  startLabel: string
  start: (cancellation: AbortSignal) => Promise<NewLesson | null>
}>()

const route = useRoute()
const router = useRouter()
const { state, runAction, cancelAction } = useServerAction()
const { state: mediaState, runAction: runMediaAction } = useServerAction()
const { state: toolState, runAction: runToolAction } = useServerAction()
const { customTools, finishedTool, reloadCustomTools } = useSubjectTools(props.subjectId)
const media = ref<MediaItem[]>([])
const questionForm = useTemplateRef('questionForm')
const lessonParts = computed(() => listLessonParts(props.inquiries))
const lastInquiryId = computed(() => props.inquiries.at(-1)?.id ?? null)
const chosenInquiryId = ref(lastInquiryId.value)
const selectedInquiryId = computed(() => chosenInquiryId.value ?? lastInquiryId.value)
const selectedInquiry = computed(() =>
  props.inquiries.find(({ id }) => id === selectedInquiryId.value),
)
const openInquiryIds = ref(new Set(lastInquiryId.value === null ? [] : [lastInquiryId.value]))
const finishedVideoSearches = computed(
  () => props.inquiries.filter(({ id }) => videoSearches.value[id]?.status === 'finished').length,
)

onMounted(async () => {
  if (props.isVisible) {
    scrollToLastPart()
  } else {
    watch(() => props.isVisible, scrollToLastPart, { once: true })
  }
  await runMediaAction(reloadMedia)
  await openLinkedPassage()
})

watch(() => route.hash, openLinkedPassage)
watch(
  () => props.inquiries,
  () => runToolAction(reloadCustomTools),
  { immediate: true },
)
watch(finishedVideoSearches, () => runMediaAction(reloadMedia))

useKeyboardShortcuts({
  w: whenVisible(askWhy),
  q: whenVisible(openQuestionForm),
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

async function openQuestionForm() {
  setQuestionDrawer('open')
  await nextTick()
  questionForm.value?.focus()
}

async function scrollToLastPart() {
  const hasEarlierParts = props.inquiries.length > 1
  if (props.opensAtLastPart && hasEarlierParts && route.hash === '' && lastInquiryId.value) {
    await nextTick()
    document.getElementById(lastInquiryId.value)?.scrollIntoView({ block: 'start' })
  }
}

async function openLinkedPassage() {
  const inquiryIds = props.inquiries.map(({ id }) => id)
  const linkedPassage = findLinkedPassage(route.hash, inquiryIds)
  if (linkedPassage !== undefined && inquiryIds.includes(linkedPassage.inquiryId)) {
    const { inquiryId, markId } = linkedPassage
    openInquiry(inquiryId)
    await scrollTo(markId, markId === inquiryId ? 'start' : 'center')
    await router.replace({ hash: '', query: route.query })
  }
}

async function reloadMedia() {
  media.value = await loadMedia(props.subjectId)
}

function askWhy() {
  if (selectedInquiryId.value !== null) {
    askQuestion(translate(WHY_QUESTION))
  }
}

function askQuestion(question: string, attachments: QuestionAttachment[] = []) {
  const parentInquiryId = selectedInquiryId.value
  return runAction(async (cancellation) => {
    const { inquiry_id } = await askAboutSubject(
      props.subjectId,
      question,
      attachments,
      parentInquiryId,
      cancellation,
    )
    await Promise.all([props.reloadSubject(), attachments.length > 0 ? reloadMedia() : undefined])
    await showInquiry(inquiry_id)
  })
}

function startLesson() {
  return runAction(async (cancellation) => {
    const newLesson = await props.start(cancellation)
    await props.reloadSubject()
    if (lastInquiryId.value !== null) {
      openInquiry(lastInquiryId.value)
      if (newLesson?.video_would_help) {
        searchVideosForNewLesson(lastInquiryId.value)
      }
    }
  })
}

function selectNeighbor(offset: number) {
  const currentIndex = props.inquiries.findIndex(({ id }) => id === selectedInquiryId.value)
  const neighbor = props.inquiries[currentIndex + offset]
  if (neighbor !== undefined) {
    showInquiry(neighbor.id)
  }
}

function openInquiry(inquiryId: string) {
  openInquiryIds.value.add(inquiryId)
  chosenInquiryId.value = inquiryId
}

function toggleInquiry(inquiryId: string) {
  if (inquiryId !== selectedInquiryId.value || !openInquiryIds.value.has(inquiryId)) {
    openInquiry(inquiryId)
    return
  }
  openInquiryIds.value.delete(inquiryId)
  chosenInquiryId.value = lastInquiryId.value
}

async function showInquiry(inquiryId: string) {
  openInquiry(inquiryId)
  await scrollTo(inquiryId, 'start')
}

async function showFinishedTool({ id, inquiry_id }: CustomToolUse) {
  finishedTool.value = undefined
  openInquiry(inquiry_id)
  await scrollTo(id, 'center')
}

async function scrollTo(elementId: string, block: ScrollLogicalPosition) {
  await nextTick()
  document.getElementById(elementId)?.scrollIntoView({ block, behavior: 'smooth' })
}
</script>

<template>
  <div class="flex flex-1 flex-col">
    <div class="page flex-1">
      <ActionFeedback
        v-if="mediaState.status === 'failed'"
        :state="mediaState"
        running-message=""
      />
      <ActionFeedback v-if="toolState.status === 'failed'" :state="toolState" running-message="" />
      <slot name="introduction"></slot>
      <InquiryItem
        v-for="{ inquiry, earlierInquiry } in lessonParts"
        :key="inquiry.id"
        :subject-id="subjectId"
        :inquiry="inquiry"
        :earlier-inquiry="earlierInquiry"
        :is-open="openInquiryIds.has(inquiry.id)"
        :is-selected="inquiry.id === selectedInquiryId"
        :media="media.filter(({ inquiry_id }) => inquiry_id === inquiry.id)"
        :reload-media="reloadMedia"
        @select="toggleInquiry(inquiry.id)"
        @show-earlier="showInquiry"
      >
        <template #tools>
          <CustomToolCard
            v-for="toolUse in customTools.filter(({ inquiry_id }) => inquiry_id === inquiry.id)"
            :key="toolUse.id"
            :tool-use="toolUse"
            :reload-tools="reloadCustomTools"
          />
        </template>
        <MediaGallery
          :inquiry-id="inquiry.id"
          :media="media.filter(({ inquiry_id }) => inquiry_id === inquiry.id)"
          :reload-media="reloadMedia"
        />
      </InquiryItem>
      <slot></slot>
    </div>

    <footer class="sticky bottom-0 border-t border-border bg-surface">
      <div class="mx-auto grid max-w-reading gap-2 px-content py-2 empty:hidden">
        <ActionFeedback
          :state="state"
          :running-message="translate('Thinking…')"
          :cancel="cancelAction"
        />
        <p v-if="finishedTool" class="flex items-center justify-between gap-3" role="status">
          {{ translate('Your tool is ready.') }}
          <button type="button" class="button" @click="showFinishedTool(finishedTool)">
            {{ translate('Show') }}
          </button>
        </p>
      </div>
      <QuestionDrawer v-if="selectedInquiry">
        <QuestionForm
          ref="questionForm"
          :answered-question="describeQuestion(selectedInquiry.question)"
          :is-disabled="state.status === 'running'"
          :ask-question="askQuestion"
        />
      </QuestionDrawer>
      <div v-else class="mx-auto grid max-w-reading px-content py-bar-y">
        <button
          type="button"
          class="primary-button"
          :disabled="state.status === 'running'"
          @click="startLesson"
        >
          {{ startLabel }}
        </button>
      </div>
    </footer>
  </div>
</template>
