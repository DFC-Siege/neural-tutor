<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { bookmarks, reloadBookmarks } from '../annotations/bookmarks/bookmark'
import { describeMarkId } from '../annotations/bookmarks/highlight_marks'
import { reloadFavorites } from '../annotations/favorite'
import FavoriteButton from '../annotations/FavoriteButton.vue'
import NoteList from '../annotations/NoteList.vue'
import { masteryDescriptions } from '../knowledge_graph/mastery'
import {
  describeCategoryPath,
  findCategoryPath,
  findRelatedSubjects,
  knowledgeOverview,
  reloadKnowledgeOverview,
} from '../knowledge_graph/knowledge_overview'
import { reloadPracticeCards } from '../practice/practice_card'
import { useServerAction } from '../server/server_action'
import SourceList from '../sources/SourceList.vue'
import ToolWorkbench from '../tools/ToolWorkbench.vue'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import PracticePanel from './PracticePanel.vue'
import { deleteSubject, loadSubject, type SubjectDetails } from './subject'
import SubjectLesson from './SubjectLesson.vue'

const props = defineProps<{ subjectId: string; chapterId?: string }>()

const viewLabels = {
  lesson: 'Lesson',
  practice: 'Practice',
  tools: 'Tools',
  notes: 'Notes',
  sources: 'Sources',
}
type SubjectView = keyof typeof viewLabels

const route = useRoute()
const router = useRouter()
const { state, runAction } = useServerAction()
const subject = ref<SubjectDetails>()
const selectedView = ref<SubjectView>(route.query.view === 'practice' ? 'practice' : 'lesson')

const overviewOfSubject = computed(() =>
  knowledgeOverview.value?.subjects.find(({ id }) => id === props.subjectId),
)
const categoryPath = computed(() => {
  const categoryId = overviewOfSubject.value?.category_id
  return knowledgeOverview.value && categoryId
    ? findCategoryPath(knowledgeOverview.value, categoryId)
    : []
})
const mastery = computed(() => {
  const progress = overviewOfSubject.value?.progress
  return progress?.status === 'explored' ? progress.mastery : null
})
const relatedSubjects = computed(() =>
  knowledgeOverview.value ? findRelatedSubjects(knowledgeOverview.value, props.subjectId) : [],
)
const visibleViews = computed(() =>
  (Object.keys(viewLabels) as SubjectView[]).filter(
    (view) => view !== 'practice' || (subject.value?.inquiries.length ?? 0) > 0,
  ),
)

onMounted(() =>
  runAction(async () => {
    await reload()
    await openLinkedChapter()
  }),
)

async function reload() {
  const [loadedSubject] = await Promise.all([
    loadSubject(props.subjectId),
    reloadKnowledgeOverview(),
    reloadPracticeCards(),
    reloadBookmarks(),
    reloadFavorites(),
  ])
  subject.value = loadedSubject
}

async function openLinkedChapter() {
  const linkedBookmark = bookmarks.value.find(({ id }) => route.hash === `#${describeMarkId(id)}`)
  const linkedInquiry = subject.value?.inquiries.find(({ id }) => id === linkedBookmark?.inquiry_id)
  const chapterId = linkedInquiry?.chapter_id ?? null
  if (chapterId !== null && chapterId !== props.chapterId) {
    await router.replace({
      name: 'chapter',
      params: { subjectId: props.subjectId, chapterId },
      hash: route.hash,
    })
  }
}

function confirmDeletion(title: string) {
  const bookmarkCount = bookmarks.value.filter(
    ({ subject_id }) => subject_id === props.subjectId,
  ).length
  const lostBookmarks = bookmarkCount > 0 ? `, including ${bookmarkCount} bookmarks` : ''
  if (window.confirm(`Delete "${title}" with its questions and notes${lostBookmarks}?`)) {
    return runAction(async () => {
      await deleteSubject(props.subjectId)
      await router.push({ name: 'home' })
    })
  }
}
</script>

<template>
  <main class="flex flex-col">
    <div class="mx-auto w-full max-w-reading px-content pt-8">
      <p v-if="categoryPath.length > 0" class="text-sm text-muted">
        {{ describeCategoryPath(categoryPath) }}
      </p>
      <ActionFeedback :state="state" running-message="Opening…" />
      <template v-if="subject">
        <div class="flex items-start justify-between gap-2">
          <h1 class="page-title wrap-anywhere">{{ subject.title }}</h1>
          <FavoriteButton :subject-id="subjectId" />
        </div>
        <p v-if="mastery" class="text-sm text-muted">
          {{ masteryDescriptions[mastery.level] }} · review on
          {{ new Date(mastery.next_review_at).toLocaleDateString() }}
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
            {{ viewLabels[view] }}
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
            :lesson-tools="subject.inquiries.flatMap(({ tools }) => tools)"
          />
          <NoteList v-else-if="selectedView === 'notes'" :subject-id="subjectId" />
          <SourceList v-else-if="selectedView === 'sources'" :subject-id="subjectId" />
        </KeepAlive>
      </div>
    </template>
  </main>
</template>
