<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { formatDate, translate } from '../localization/translate'
import { bookmarks, reloadBookmarks } from '../annotations/bookmarks/bookmark'
import { reloadFavorites } from '../annotations/favorite'
import FavoriteButton from '../annotations/FavoriteButton.vue'
import { reloadNotes } from '../annotations/notes/note'
import NoteList from '../annotations/notes/NoteList.vue'
import { findLinkedPassage } from '../annotations/lesson_text/linked_passage'
import { forgetNewAttempts } from '../exercises/lesson_exercise'
import { masteryDescriptions } from '../knowledge_graph/mastery'
import {
  describeCategoryPath,
  findCategoryPath,
  findRelatedSubjects,
  knowledgeOverview,
  reloadKnowledgeOverview,
} from '../knowledge_graph/knowledge_overview'
import { locateTeachingPlace } from '../knowledge_graph/lesson_location'
import { lessonCorrections } from '../lesson_review/lesson_correction'
import { reloadPracticeCards } from '../practice/practice_card'
import { useServerAction } from '../server/server_action'
import SourceList from '../sources/SourceList.vue'
import ToolWorkbench from '../tools/ToolWorkbench.vue'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import PracticePanel from './PracticePanel.vue'
import { deleteSubject, loadSubject, type SubjectDetails } from './subject'
import SubjectLesson from './SubjectLesson.vue'
import TaughtHereNotice from './TaughtHereNotice.vue'

const props = defineProps<{ subjectId: string; chapterId?: string }>()

const viewLabels = {
  lesson: 'Lesson',
  practice: 'Practice',
  tools: 'Tools',
  notes: 'Notes',
  sources: 'Sources',
} as const
type SubjectView = keyof typeof viewLabels

const route = useRoute()
const router = useRouter()
const { state, runAction } = useServerAction()
const subject = ref<SubjectDetails>()
const isOutdated = ref(false)
const selectedView = ref<SubjectView>(route.query.view === 'practice' ? 'practice' : 'lesson')

const overviewOfSubject = computed(() =>
  knowledgeOverview.value?.subjects.find(({ id }) => id === props.subjectId),
)
const categoryPaths = computed(() => {
  const overview = knowledgeOverview.value
  const categoryIds = overviewOfSubject.value?.category_ids ?? []
  return overview
    ? categoryIds.map((id) => describeCategoryPath(findCategoryPath(overview, id)))
    : []
})
const mastery = computed(() => {
  const progress = overviewOfSubject.value?.progress
  return progress?.status === 'explored' ? progress.mastery : null
})
const relatedSubjects = computed(() =>
  knowledgeOverview.value ? findRelatedSubjects(knowledgeOverview.value, props.subjectId) : [],
)
const hiddenViews = computed<Partial<Record<SubjectView, boolean>>>(() => ({
  practice: subject.value?.inquiries.length === 0,
  tools: subject.value?.useful_tools.length === 0,
}))
const inquiryIds = computed(() => subject.value?.inquiries.map(({ id }) => id) ?? [])
const correctionsOfSubject = computed(() =>
  lessonCorrections.value
    .filter(({ subject_id }) => subject_id === props.subjectId)
    .map(({ inquiry_id, corrected_mistakes }) => `${inquiry_id} ${corrected_mistakes.length}`)
    .join(),
)
const visibleViews = computed(() =>
  (Object.keys(viewLabels) as SubjectView[]).filter((view) => !hiddenViews.value[view]),
)

onMounted(() =>
  runAction(async () => {
    await reload()
    if (route.params.subjectId === props.subjectId) {
      await (openTeachingPlace() ?? openLinkedChapter())
    }
  }),
)

watch(
  () => route.hash,
  (hash) => {
    if (findLinkedPassage(hash, inquiryIds.value) !== undefined) {
      selectedView.value = 'lesson'
      return openLinkedChapter()
    }
  },
)

watch(correctionsOfSubject, () => (isOutdated.value = true))
watch([isOutdated, () => state.value.status], () => {
  if (isOutdated.value && state.value.status !== 'running') {
    isOutdated.value = false
    return runAction(reload)
  }
})

async function reload() {
  const [loadedSubject] = await Promise.all([
    loadSubject(props.subjectId),
    reloadKnowledgeOverview(),
    reloadPracticeCards(),
    reloadBookmarks(),
    reloadFavorites(),
    reloadNotes(props.subjectId),
  ])
  forgetNewAttempts(loadedSubject.inquiries.flatMap(({ exercises }) => exercises))
  subject.value = loadedSubject
}

function openTeachingPlace() {
  const progress = overviewOfSubject.value?.progress
  if (progress?.status === 'taught_elsewhere' && route.query.approach !== 'separate') {
    return router.replace({
      ...locateTeachingPlace(progress.place),
      query: { taught: props.subjectId },
    })
  }
}

async function openLinkedChapter() {
  const linkedPassage = findLinkedPassage(route.hash, inquiryIds.value)
  if (linkedPassage !== undefined) {
    await router.replace({
      ...locateInquiry(linkedPassage.inquiryId),
      hash: route.hash,
      query: route.query,
    })
  }
}

function locateInquiry(inquiryId: string) {
  const { subjectId } = props
  const inquiry = subject.value?.inquiries.find(({ id }) => id === inquiryId)
  const chapterId = inquiry?.chapter_id ?? null
  return chapterId === null
    ? { name: 'subject', params: { subjectId } }
    : { name: 'chapter', params: { subjectId, chapterId } }
}

function confirmDeletion(title: string) {
  const bookmarkCount = bookmarks.value.filter(
    ({ subject_id }) => subject_id === props.subjectId,
  ).length
  const question =
    bookmarkCount > 0
      ? translate('Delete “{title}” with its questions, notes and bookmarks ({count})?', {
          title,
          count: bookmarkCount,
        })
      : translate('Delete “{title}” with its questions and notes?', { title })
  if (window.confirm(question)) {
    return runAction(async () => {
      await deleteSubject(props.subjectId)
      await router.push({ name: 'home' })
    })
  }
}
</script>

<template>
  <main class="flex flex-col">
    <TaughtHereNotice
      v-if="typeof route.query.taught === 'string'"
      :taught-subject-id="route.query.taught"
    />
    <div class="mx-auto w-full max-w-reading px-content pt-8">
      <p v-for="path in categoryPaths" :key="path" class="text-sm text-muted">{{ path }}</p>
      <ActionFeedback :state="state" :running-message="translate('Opening…')" />
      <template v-if="subject">
        <div class="flex items-start justify-between gap-2">
          <h1 class="page-title wrap-anywhere">{{ subject.title }}</h1>
          <FavoriteButton :subject-id="subjectId" />
        </div>
        <p v-if="mastery" class="text-sm text-muted">
          {{ translate(masteryDescriptions[mastery.level]) }} ·
          {{ translate('review on {date}', { date: formatDate(mastery.next_review_at) }) }}
        </p>
        <div class="mt-5 flex gap-5 overflow-x-auto border-b border-border" role="tablist">
          <button
            v-for="view in visibleViews"
            :key="view"
            type="button"
            role="tab"
            class="cursor-pointer border-b-2 border-transparent py-2 whitespace-nowrap text-muted hover:text-content aria-selected:border-accent aria-selected:text-content"
            :aria-selected="view === selectedView"
            @click="selectedView = view"
          >
            {{ translate(viewLabels[view]) }}
          </button>
        </div>
      </template>
    </div>

    <template v-if="subject">
      <SubjectLesson
        v-show="selectedView === 'lesson'"
        :subject="subject"
        :chapter-id="chapterId"
        :is-visible="selectedView === 'lesson'"
        :related-subjects="relatedSubjects"
        :reload-subject="reload"
        @delete="confirmDeletion(subject.title)"
      />
      <div v-show="selectedView !== 'lesson'" class="page">
        <KeepAlive>
          <PracticePanel
            v-if="selectedView === 'practice'"
            :subject-id="subjectId"
            @tested="runAction(reloadKnowledgeOverview)"
          />
          <ToolWorkbench
            v-else-if="selectedView === 'tools'"
            :useful-kinds="subject.useful_tools"
            :lesson-tools="subject.inquiries.flatMap(({ tools }) => tools)"
          />
          <NoteList
            v-else-if="selectedView === 'notes'"
            :subject-id="subjectId"
            :locate-inquiry="locateInquiry"
          />
          <SourceList v-else-if="selectedView === 'sources'" :subject-id="subjectId" />
        </KeepAlive>
      </div>
    </template>
  </main>
</template>
