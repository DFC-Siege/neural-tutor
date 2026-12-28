<script setup lang="ts">
import { translate } from '../localization/translate'
import { favoriteSubjectIds } from '../annotations/favorite'
import { collapsedCategoryIds, toggleCategory } from './collapsed_categories'
import type { SubjectTree } from './subject_tree'

const props = defineProps<{ tree: SubjectTree; isSearching: boolean }>()
defineEmits<{ hoverSubject: [subjectId: string | null] }>()

function isExpanded(categoryId: string) {
  return props.isSearching || !collapsedCategoryIds.value.has(categoryId)
}
</script>

<template>
  <ul class="grid gap-0.5">
    <li v-for="branch in tree.branches" :key="branch.category.id">
      <button
        type="button"
        class="flex w-full cursor-pointer items-center gap-2 rounded-control px-2 py-1 text-left font-semibold hover:bg-background"
        :aria-expanded="isExpanded(branch.category.id)"
        @click="toggleCategory(branch.category.id)"
      >
        <span class="w-3 text-muted" aria-hidden="true">
          {{ isExpanded(branch.category.id) ? '▾' : '▸' }}
        </span>
        {{ branch.category.name }}
      </button>
      <SubjectTreeBranch
        v-if="isExpanded(branch.category.id)"
        class="ml-3 border-l border-border pl-2"
        :tree="branch"
        :is-searching="isSearching"
        @hover-subject="$emit('hoverSubject', $event)"
      />
    </li>
    <li v-for="subject in tree.subjects" :key="subject.id">
      <RouterLink
        class="flex items-center gap-2 rounded-control px-2 py-1 hover:bg-background"
        :class="{ 'text-muted': subject.progress.status !== 'explored' }"
        :to="{ name: 'subject', params: { subjectId: subject.id } }"
        :title="subject.summary"
        @mouseenter="$emit('hoverSubject', subject.id)"
        @mouseleave="$emit('hoverSubject', null)"
        @focus="$emit('hoverSubject', subject.id)"
        @blur="$emit('hoverSubject', null)"
      >
        <span
          class="size-2.5 shrink-0 rounded-full border border-accent"
          :class="{ 'bg-accent': subject.progress.status === 'explored' }"
          aria-hidden="true"
        ></span>
        <span class="wrap-anywhere">{{ subject.title }}</span>
        <span
          v-if="favoriteSubjectIds.has(subject.id)"
          class="ml-auto text-highlight"
          :aria-label="translate('Favorite')"
          >★</span
        >
      </RouterLink>
    </li>
  </ul>
</template>
