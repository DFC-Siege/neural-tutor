<script setup lang="ts">
import { computed, onMounted } from 'vue'
import {
  knowledgeOverview,
  reloadKnowledgeOverview,
} from '../knowledge_graph/knowledge_overview'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import BookmarkButton from './BookmarkButton.vue'
import { bookmarks, groupBookmarksByCategory, reloadBookmarks } from './bookmark'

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
      <h1 class="page-title">Bookmarks</h1>
      <ActionFeedback :state="state" running-message="Loading your bookmarks…" />
      <p v-if="state.status === 'idle' && bookmarks.length === 0" class="text-muted">
        Press ☆ next to an answer to find it back here.
      </p>
      <section
        v-for="{ categoryPath, subjects } in bookmarkedCategories"
        :key="categoryPath"
        class="grid gap-4"
      >
        <h2 class="text-sm text-muted">{{ categoryPath }}</h2>
        <div v-for="{ subject, bookmarks: subjectBookmarks } in subjects" :key="subject.id">
          <h3 class="section-title">{{ subject.title }}</h3>
          <ul>
            <li v-for="{ inquiry_id, question } in subjectBookmarks" :key="inquiry_id" class="flex">
              <BookmarkButton :inquiry-id="inquiry_id" />
              <RouterLink
                class="text-link py-1"
                :to="{ name: 'subject', params: { subjectId: subject.id }, hash: `#${inquiry_id}` }"
              >
                {{ question }}
              </RouterLink>
            </li>
          </ul>
        </div>
      </section>
    </div>
  </main>
</template>
