<script setup lang="ts">
import { useRouter } from 'vue-router'
import { translate } from '../localization/translate'
import { outgoingRelations, type RelatedSubject } from '../knowledge_graph/knowledge_overview'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { openSuggestion, type SubjectSuggestion } from './subject_suggestion'

defineProps<{ relatedSubjects: RelatedSubject[]; suggestions: SubjectSuggestion[] }>()

const router = useRouter()
const { state, runAction } = useServerAction()

function open(suggestionId: string) {
  return runAction(async () => {
    const subjectId = await openSuggestion(suggestionId)
    await router.push({ name: 'subject', params: { subjectId } })
  })
}
</script>

<template>
  <section v-if="relatedSubjects.length + suggestions.length > 0" class="my-4">
    <h2 class="section-title">{{ translate('Continue with') }}</h2>
    <ul class="my-3 grid gap-4 sm:grid-cols-2">
      <li
        v-for="{ subject, relation } in relatedSubjects"
        :key="`${relation}-${subject.id}`"
        class="grid content-start justify-items-start"
      >
        <small class="text-muted">{{ translate(relation) }}</small>
        <RouterLink class="text-link" :to="{ name: 'subject', params: { subjectId: subject.id } }">
          {{ subject.title }}
        </RouterLink>
        <span class="text-sm">{{ subject.summary }}</span>
      </li>
      <li
        v-for="{ id, title, summary, kind } in suggestions"
        :key="id"
        class="grid content-start justify-items-start"
      >
        <small class="text-muted">
          {{ translate(outgoingRelations[kind]) }} · {{ translate('new') }}
        </small>
        <button
          type="button"
          class="text-link text-left"
          :disabled="state.status === 'running'"
          @click="open(id)"
        >
          {{ title }}
        </button>
        <span class="text-sm">{{ summary }}</span>
      </li>
    </ul>
    <ActionFeedback :state="state" :running-message="translate('Opening…')" />
  </section>
</template>
