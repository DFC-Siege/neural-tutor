<script setup lang="ts">
import { ref } from 'vue'
import type { RouteLocationAsRelativeGeneric } from 'vue-router'
import { translate } from '../../localization/translate'
import { renderMarkdown } from '../../user_interface/markdown'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import { describeMarkId } from '../passages/passage_marks'
import { addNote, changeNote, deleteNote, reloadNotes, subjectNotes } from './note'
import NoteEditor from './NoteEditor.vue'

const props = defineProps<{
  subjectId: string
  locateInquiry: (inquiryId: string) => RouteLocationAsRelativeGeneric
}>()

const { state, runAction } = useServerAction()
const editedNoteId = ref<string>()

async function add(content: string) {
  const outcome = await runAction(() => addNote(props.subjectId, content))
  if (outcome === 'succeeded') {
    await runAction(() => reloadNotes(props.subjectId))
  }
  return outcome
}

function change(noteId: string, content: string) {
  return runAction(async () => {
    await changeNote(noteId, content)
    await reloadNotes(props.subjectId)
    editedNoteId.value = undefined
  })
}

function confirmDeletion(noteId: string) {
  if (window.confirm(translate('Delete this note?'))) {
    return runAction(async () => {
      await deleteNote(noteId)
      await reloadNotes(props.subjectId)
    })
  }
}
</script>

<template>
  <section class="grid gap-6">
    <article
      v-for="note in subjectNotes"
      :key="note.id"
      class="min-w-0 rounded-control border border-border bg-surface p-content"
    >
      <RouterLink
        v-if="note.passage"
        class="mb-3 line-clamp-3 border-l-3 border-accent pl-3 text-sm text-muted wrap-anywhere hover:text-accent"
        :title="translate('Open in the lesson')"
        :to="{
          ...locateInquiry(note.passage.inquiry_id),
          hash: `#${describeMarkId('note', note.id)}`,
        }"
      >
        {{ note.passage.quote }}
      </RouterLink>
      <NoteEditor
        v-if="note.id === editedNoteId"
        :initial-content="note.content"
        :is-disabled="state.status === 'running'"
        :cancel="() => (editedNoteId = undefined)"
        :save="(content) => change(note.id, content)"
      />
      <template v-else>
        <div
          class="prose max-w-none prose-theme wrap-anywhere"
          v-html="renderMarkdown(note.content)"
        ></div>
        <div class="mt-3 flex gap-2 text-sm">
          <button
            v-if="editedNoteId === undefined"
            type="button"
            class="icon-button"
            @click="editedNoteId = note.id"
          >
            {{ translate('Edit') }}
          </button>
          <button type="button" class="icon-button" @click="confirmDeletion(note.id)">
            {{ translate('Delete') }}
          </button>
        </div>
      </template>
    </article>
    <NoteEditor
      v-show="editedNoteId === undefined"
      initial-content=""
      :is-disabled="state.status === 'running'"
      :save="add"
    />
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
  </section>
</template>
