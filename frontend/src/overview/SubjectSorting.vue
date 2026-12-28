<script setup lang="ts">
import { onBeforeUnmount } from 'vue'
import { reloadKnowledgeOverview } from '../knowledge_graph/knowledge_overview'
import { translate } from '../localization/translate'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { sortSubjects } from './subject_sorting'

const { state, runAction, cancelAction } = useServerAction()

onBeforeUnmount(cancelAction)

function sort() {
  return runAction(async (cancellation) => {
    try {
      await sortSubjects(cancellation)
    } finally {
      await reloadKnowledgeOverview()
    }
  })
}
</script>

<template>
  <section class="grid justify-items-start gap-2 rounded-control border border-border p-4 text-sm">
    <p class="text-muted">
      {{
        translate(
          'Subjects can now belong to several topics. Your model can sort the ones you already have.',
        )
      }}
    </p>
    <button type="button" class="button" :disabled="state.status === 'running'" @click="sort">
      {{ translate('Sort my subjects') }}
    </button>
    <ActionFeedback
      :state="state"
      :running-message="translate('Sorting your subjects…')"
      :cancel="cancelAction"
    />
  </section>
</template>
