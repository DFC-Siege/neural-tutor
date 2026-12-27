<script setup lang="ts">
import { translate } from '../../localization/translate'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import { addPassageNote, changeNote, type PassageNote } from '../notes/note'
import NoteEditor from '../notes/NoteEditor.vue'
import type { Passage } from '../passages/text_range'

export type NoteDraft = { kind: 'new'; passage: Passage } | { kind: 'existing'; note: PassageNote }

const props = defineProps<{ inquiryId: string; draft: NoteDraft }>()
const emit = defineEmits<{ saved: []; close: [] }>()

const { state, runAction } = useServerAction()

function save(content: string) {
  return runAction(async () => {
    await (props.draft.kind === 'new'
      ? addPassageNote(props.inquiryId, props.draft.passage, content)
      : changeNote(props.draft.note.id, content))
    emit('saved')
  })
}
</script>

<template>
  <section
    class="grid gap-2 rounded-control border border-border bg-surface p-3 shadow-lg"
    :aria-label="translate('Note on this text')"
  >
    <blockquote class="line-clamp-2 border-l-3 border-accent pl-2 text-sm text-muted wrap-anywhere">
      {{ draft.kind === 'new' ? draft.passage.quote : draft.note.passage.quote }}
    </blockquote>
    <NoteEditor
      :initial-content="draft.kind === 'new' ? '' : draft.note.content"
      :is-disabled="state.status === 'running'"
      :save="save"
      :cancel="() => $emit('close')"
      has-focus
    />
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
  </section>
</template>
