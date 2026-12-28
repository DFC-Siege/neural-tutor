<script setup lang="ts">
import { computed, onMounted, ref, useTemplateRef } from 'vue'
import { useRouter } from 'vue-router'
import { translate } from '../localization/translate'
import { favoriteSubjectIds, reloadFavorites } from '../annotations/favorite'
import { knowledgeOverview, reloadKnowledgeOverview } from '../knowledge_graph/knowledge_overview'
import NewSubjectForm from '../learning/NewSubjectForm.vue'
import { dueCards, reloadPracticeCards } from '../practice/practice_card'
import { useServerAction } from '../server/server_action'
import SubjectCloud from '../subject_cloud/SubjectCloud.vue'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { collapsedCategoryIds, setCollapsedCategories } from './collapsed_categories'
import SubjectSorting from './SubjectSorting.vue'
import { needsSorting } from './subject_sorting'
import SubjectTreeBranch from './SubjectTreeBranch.vue'
import { buildSubjectTree, findDueSubjects } from './subject_tree'

const router = useRouter()
const { state, runAction } = useServerAction()
const searchText = ref('')
const subjectCloud = useTemplateRef('subjectCloud')

const tree = computed(() =>
  knowledgeOverview.value
    ? buildSubjectTree(knowledgeOverview.value, searchText.value)
    : { branches: [], subjects: [] },
)
const dueSubjects = computed(() => {
  const subjectIdsWithDueCards = new Set(dueCards.value.map(({ subject_id }) => subject_id))
  return knowledgeOverview.value
    ? findDueSubjects(knowledgeOverview.value, subjectIdsWithDueCards, new Date())
    : []
})
const hasCollapsedCategory = computed(() =>
  knowledgeOverview.value?.categories.some(({ id }) => collapsedCategoryIds.value.has(id)),
)

onMounted(() =>
  runAction(async () => {
    await Promise.all([reloadKnowledgeOverview(), reloadFavorites(), reloadPracticeCards()])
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
  <main
    class="flex flex-col gap-5 bg-surface p-content md:flex-row md:gap-0 md:overflow-hidden! md:bg-transparent md:p-0"
  >
    <div
      class="contents flex-col gap-5 border-border bg-surface p-content md:flex md:w-sidebar md:shrink-0 md:overflow-y-auto md:border-r"
    >
      <NewSubjectForm @introduced="openSubject" />
      <ActionFeedback :state="state" :running-message="translate('Loading your subjects…')" />

      <section v-if="dueSubjects.length > 0" class="grid gap-1">
        <h2 class="section-title">{{ translate('Time to review') }}</h2>
        <RouterLink
          v-for="subject in dueSubjects"
          :key="subject.id"
          class="text-link"
          :to="{ name: 'subject', params: { subjectId: subject.id }, query: { view: 'practice' } }"
        >
          {{ subject.title }}
        </RouterLink>
      </section>

      <SubjectSorting v-if="knowledgeOverview && needsSorting(knowledgeOverview)" />

      <section
        v-if="knowledgeOverview && knowledgeOverview.subjects.length > 0"
        class="order-1 grid gap-3 md:order-none"
      >
        <div class="flex items-center justify-between">
          <h2 class="section-title">{{ translate('Your subjects') }}</h2>
          <button
            v-if="hasCollapsedCategory"
            type="button"
            class="icon-button text-sm"
            @click="setCollapsedCategories([])"
          >
            {{ translate('Expand all') }}
          </button>
          <button v-else type="button" class="icon-button text-sm" @click="collapseAllCategories">
            {{ translate('Collapse all') }}
          </button>
        </div>
        <input
          v-model="searchText"
          type="search"
          class="text-field"
          :placeholder="translate('Search your subjects')"
          :aria-label="translate('Search your subjects')"
        />
        <SubjectTreeBranch
          :tree="tree"
          :is-searching="searchText.trim() !== ''"
          @hover-subject="subjectCloud?.hoverSubject($event)"
        />
      </section>
    </div>
    <div
      class="-mx-content h-(--size-cloud) min-w-0 shrink-0 border-y border-border bg-background md:mx-0 md:h-auto md:flex-1 md:border-y-0"
    >
      <SubjectCloud
        v-if="knowledgeOverview && knowledgeOverview.subjects.length > 0"
        ref="subjectCloud"
        :overview="knowledgeOverview"
        :favorite-subject-ids="favoriteSubjectIds"
        :search-text="searchText"
        @open-subject="openSubject"
      />
      <p v-else-if="knowledgeOverview" class="p-content pt-form-top text-center text-muted">
        {{ translate('Your subjects grow here. Name anything you are curious about to begin.') }}
      </p>
    </div>
  </main>
</template>
