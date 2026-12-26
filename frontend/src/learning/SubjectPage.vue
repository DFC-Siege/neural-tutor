<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { bookmarks, reloadBookmarks } from '../annotations/bookmarks/bookmark'
import NoteList from '../annotations/NoteList.vue'
import QuizPanel from '../assessment/QuizPanel.vue'
import { masteryDescriptions } from '../knowledge_graph/mastery'
import {
  describeCategoryPath,
  findCategoryPath,
  findRelatedSubjects,
  knowledgeOverview,
  reloadKnowledgeOverview,
} from '../knowledge_graph/knowledge_overview'
import { useServerAction } from '../server/server_action'
import SourceList from '../sources/SourceList.vue'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { reloadWords, words } from '../vocabulary/word'
import WordList from '../vocabulary/WordList.vue'
import LessonView from './LessonView.vue'
import { deleteSubject, loadSubject, type SubjectDetails } from './subject'

const props = defineProps<{ subjectId: string }>()

const viewLabels = {
  lesson: 'Lesson',
  test: 'Test yourself',
  words: 'Words',
  notes: 'Notes',
  sources: 'Sources',
}
type SubjectView = keyof typeof viewLabels

const route = useRoute()
const router = useRouter()
const { state, runAction } = useServerAction()
const subject = ref<SubjectDetails>()
const selectedView = ref<SubjectView>(route.query.view === 'test' ? 'test' : 'lesson')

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
const subjectWords = computed(() =>
  words.value.filter(({ subject_id }) => subject_id === props.subjectId),
)
const visibleViews = computed(() =>
  (Object.keys(viewLabels) as SubjectView[]).filter((view) => {
    switch (view) {
      case 'test':
        return (subject.value?.inquiries.length ?? 0) > 0
      case 'words':
        return subjectWords.value.length > 0 || selectedView.value === 'words'
      default:
        return true
    }
  }),
)

onMounted(() => runAction(reload))

async function reload() {
  const [loadedSubject] = await Promise.all([
    loadSubject(props.subjectId),
    reloadKnowledgeOverview(),
    reloadWords(),
    reloadBookmarks(),
  ])
  subject.value = loadedSubject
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
        <h1 class="page-title">{{ subject.title }}</h1>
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
      <LessonView
        v-show="selectedView === 'lesson'"
        :subject="subject"
        :is-visible="selectedView === 'lesson'"
        :related-subjects="relatedSubjects"
        :reload-subject="reload"
        @delete="confirmDeletion(subject.title)"
      />
      <div v-show="selectedView !== 'lesson'" class="page">
        <KeepAlive>
          <QuizPanel
            v-if="selectedView === 'test'"
            :subject-id="subjectId"
            @completed="runAction(reloadKnowledgeOverview)"
          />
          <WordList v-else-if="selectedView === 'words'" :words="subjectWords" />
          <NoteList v-else-if="selectedView === 'notes'" :subject-id="subjectId" />
          <SourceList v-else-if="selectedView === 'sources'" :subject-id="subjectId" />
        </KeepAlive>
      </div>
    </template>
  </main>
</template>
