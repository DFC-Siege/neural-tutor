<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { logOut } from '../accounts/account'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useServerAction } from '../server/server_action'
import KnowledgeGraphCanvas from '../knowledge_graph/KnowledgeGraphCanvas.vue'
import {
  findRelatedSubjects,
  loadKnowledgeOverview,
  type KnowledgeOverview,
} from '../knowledge_graph/knowledge_overview'
import NewSubjectForm from './NewSubjectForm.vue'
import SubjectPanel from './SubjectPanel.vue'

const props = defineProps<{ subjectId?: string }>()

const router = useRouter()
const { state, runAction } = useServerAction()
const introductionCount = ref(0)
const overview = ref<KnowledgeOverview>()
const relatedSubjects = computed(() =>
  overview.value && props.subjectId ? findRelatedSubjects(overview.value, props.subjectId) : [],
)

onMounted(() => runAction(reloadOverview))

async function reloadOverview() {
  overview.value = await loadKnowledgeOverview()
}

function openSubject(subjectId: string) {
  return router.push({ name: 'knowledge_graph', params: { subjectId } })
}

function closeSubject() {
  return router.push({ name: 'knowledge_graph', params: { subjectId: '' } })
}

function showIntroducedSubject(subjectId: string) {
  return runAction(async () => {
    await reloadOverview()
    await openSubject(subjectId)
    introductionCount.value += 1
  })
}

function endSession() {
  return runAction(async () => {
    await logOut()
    await router.push({ name: 'account' })
  })
}
</script>

<template>
  <div class="flex h-dvh flex-col">
    <header class="flex flex-wrap items-center gap-3 border-b border-border bg-surface px-bar-x py-bar-y">
      <NewSubjectForm @introduced="showIntroducedSubject" />
      <RouterLink class="text-link" :to="{ name: 'language_model' }">Language model</RouterLink>
      <button type="button" class="text-link" @click="endSession">Log out</button>
    </header>
    <main class="relative flex flex-1 overflow-hidden">
      <KnowledgeGraphCanvas
        v-if="overview"
        :overview="overview"
        :selected-subject-id="subjectId"
        @select-subject="openSubject"
      />
      <p v-if="overview?.subjects.length === 0" class="absolute inset-x-4 top-2/5 text-center text-muted">
        Your graph is empty. Name anything you are curious about to begin.
      </p>
      <ActionFeedback
        class="absolute top-4 left-4"
        :state="state"
        running-message="Loading your graph…"
      />
      <SubjectPanel
        v-if="subjectId"
        :key="`${subjectId}-${introductionCount}`"
        :subject-id="subjectId"
        :related-subjects="relatedSubjects"
        @graph-changed="runAction(reloadOverview)"
        @close="closeSubject"
      />
    </main>
  </div>
</template>
