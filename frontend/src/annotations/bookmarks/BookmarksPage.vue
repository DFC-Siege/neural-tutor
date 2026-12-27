<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { translate } from '../../localization/translate'
import {
  knowledgeOverview,
  reloadKnowledgeOverview,
} from '../../knowledge_graph/knowledge_overview'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import { describeMarkId } from '../passages/passage_marks'
import { bookmarks, deleteBookmark, groupBookmarksByCategory, reloadBookmarks } from './bookmark'

const { state, runAction } = useServerAction()
const bookmarkedCategories = computed(() =>
  knowledgeOverview.value ? groupBookmarksByCategory(knowledgeOverview.value, bookmarks.value) : [],
)

onMounted(() =>
  runAction(async () => {
    await Promise.all([reloadKnowledgeOverview(), reloadBookmarks()])
  }),
)
</script>

<template>
  <main>
    <div class="page grid gap-8">
      <h1 class="page-title">{{ translate('Bookmarks') }}</h1>
      <ActionFeedback :state="state" :running-message="translate('Loading your bookmarks…')" />
      <p v-if="state.status === 'idle' && bookmarks.length === 0" class="text-muted">
        {{ translate('Select text in a lesson and highlight it to find it back here.') }}
      </p>
      <section
        v-for="{ categoryPath, subjects } in bookmarkedCategories"
        :key="categoryPath"
        class="grid gap-4"
      >
        <h2 class="text-sm text-muted">{{ categoryPath }}</h2>
        <div v-for="{ subject, bookmarks: subjectBookmarks } in subjects" :key="subject.id">
          <h3 class="section-title">{{ subject.title }}</h3>
          <ul class="mt-2 grid gap-2">
            <li
              v-for="{ id, quote } in subjectBookmarks"
              :key="id"
              class="flex items-start justify-between gap-3 border-l-3 border-highlight pl-3"
            >
              <RouterLink
                class="line-clamp-4 wrap-anywhere hover:text-accent"
                :title="translate('Open in the lesson')"
                :to="{
                  name: 'subject',
                  params: { subjectId: subject.id },
                  hash: `#${describeMarkId('bookmark', id)}`,
                }"
              >
                {{ quote }}
              </RouterLink>
              <button
                type="button"
                class="icon-button text-sm"
                @click="runAction(() => deleteBookmark(id))"
              >
                {{ translate('Remove') }}
              </button>
            </li>
          </ul>
        </div>
      </section>
    </div>
  </main>
</template>
