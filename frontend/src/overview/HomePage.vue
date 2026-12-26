<script setup lang="ts">
import { computed, onMounted, ref, useTemplateRef } from 'vue'
import { useRouter } from 'vue-router'
import { bookmarkedSubjectIds, reloadBookmarks } from '../annotations/bookmarks/bookmark'
import KnowledgeGraphCanvas from '../knowledge_graph/KnowledgeGraphCanvas.vue'
import {
  knowledgeOverview,
  reloadKnowledgeOverview,
} from '../knowledge_graph/knowledge_overview'
import NewSubjectForm from '../learning/NewSubjectForm.vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { dueWords, reloadWords } from '../vocabulary/word'
import {
  collapsedCategoryIds,
  setCollapsedCategories,
  toggleCategory,
} from './collapsed_categories'
import SubjectTreeBranch from './SubjectTreeBranch.vue'
import { buildSubjectTree, findDueSubjects } from './subject_tree'

const router = useRouter()
const { state, runAction } = useServerAction()
const searchText = ref('')
const graphCanvas = useTemplateRef('graphCanvas')

const tree = computed(() =>
  knowledgeOverview.value
    ? buildSubjectTree(knowledgeOverview.value, searchText.value)
    : { branches: [], subjects: [] },
)
const dueSubjects = computed(() =>
  knowledgeOverview.value ? findDueSubjects(knowledgeOverview.value, new Date()) : [],
)
const hasCollapsedCategory = computed(() =>
  knowledgeOverview.value?.categories.some(({ id }) => collapsedCategoryIds.value.has(id)),
)
const graphMarks = computed(() => ({
  collapsedCategoryIds: collapsedCategoryIds.value,
  bookmarkedSubjectIds: bookmarkedSubjectIds.value,
}))

onMounted(() =>
  runAction(async () => {
    await Promise.all([reloadKnowledgeOverview(), reloadBookmarks(), reloadWords()])
  }),
)

function openSubject(subjectId: string) {
  return router.push({ name: 'subject', params: { subjectId } })
}

function collapseAllCategories() {
  setCollapsedCategories(knowledgeOverview.value?.categories.map(({ id }) => id) ?? [])
}
</script>

<template>
  <main class="flex flex-col md:flex-row md:overflow-hidden!">
    <div
      class="flex flex-col gap-5 border-border bg-surface p-content md:w-sidebar md:shrink-0 md:overflow-y-auto md:border-r"
    >
      <NewSubjectForm @introduced="openSubject" />
      <ActionFeedback :state="state" running-message="Loading your subjects…" />

      <section v-if="dueSubjects.length > 0 || dueWords.length > 0" class="grid gap-1">
        <h2 class="section-title">Time to review</h2>
        <RouterLink
          v-for="subject in dueSubjects"
          :key="subject.id"
          class="text-link"
          :to="{ name: 'subject', params: { subjectId: subject.id }, query: { view: 'test' } }"
        >
          {{ subject.title }}
        </RouterLink>
        <RouterLink v-if="dueWords.length > 0" class="text-link" :to="{ name: 'practice' }">
          {{ dueWords.length }} {{ dueWords.length === 1 ? 'word' : 'words' }}
        </RouterLink>
      </section>

      <section v-if="knowledgeOverview && knowledgeOverview.subjects.length > 0" class="grid gap-3">
        <div class="flex items-center justify-between">
          <h2 class="section-title">Your subjects</h2>
          <button
            v-if="hasCollapsedCategory"
            type="button"
            class="icon-button text-sm"
            @click="setCollapsedCategories([])"
          >
            Expand all
          </button>
          <button v-else type="button" class="icon-button text-sm" @click="collapseAllCategories">
            Collapse all
          </button>
        </div>
        <input
          v-model="searchText"
          type="search"
          class="text-field"
          placeholder="Search your subjects"
          aria-label="Search your subjects"
        />
        <SubjectTreeBranch
          :tree="tree"
          :is-searching="searchText.trim() !== ''"
          @focus-subject="graphCanvas?.focusSubject($event)"
        />
      </section>
    </div>
    <div class="min-h-(--size-graph) min-w-0 flex-1 md:min-h-0">
      <KnowledgeGraphCanvas
        v-if="knowledgeOverview && knowledgeOverview.subjects.length > 0"
        ref="graphCanvas"
        :overview="knowledgeOverview"
        :marks="graphMarks"
        @select-subject="openSubject"
        @toggle-category="toggleCategory"
      />
      <p v-else-if="knowledgeOverview" class="p-content pt-form-top text-center text-muted">
        Your graph grows here. Name anything you are curious about to begin.
      </p>
    </div>
  </main>
</template>
