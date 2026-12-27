<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../../localization/translate'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import { renderMarkdown } from '../../user_interface/markdown'
import { deleteBookmark } from '../bookmarks/bookmark'
import { deleteNote, reloadNotes, type PassageNote } from '../notes/note'
import type { Annotation } from '../passages/passage_marks'

const props = defineProps<{
  subjectId: string
  annotations: Annotation[]
  notes: PassageNote[]
}>()
const emit = defineEmits<{ changeNote: [note: PassageNote]; close: [] }>()

const selectedNotes = computed(() =>
  props.notes.filter((note) =>
    props.annotations.some(({ kind, id }) => kind === 'note' && id === note.id),
  ),
)
const selectedBookmarkId = computed(
  () => props.annotations.find(({ kind }) => kind === 'bookmark')?.id,
)

const { state, runAction } = useServerAction()

function removeHighlight(bookmarkId: string) {
  return runAction(async () => {
    await deleteBookmark(bookmarkId)
    emit('close')
  })
}

function confirmDeletion(noteId: string) {
  if (window.confirm(translate('Delete this note?'))) {
    return runAction(async () => {
      await deleteNote(noteId)
      await reloadNotes(props.subjectId)
      emit('close')
    })
  }
}
</script>

<template>
  <div class="grid justify-items-start gap-2 text-sm">
    <article
      v-for="note in selectedNotes"
      :key="note.id"
      class="grid w-full gap-2 rounded-control border border-border bg-surface p-3 shadow-lg"
      :aria-label="translate('Note on this text')"
    >
      <div
        class="prose prose-sm max-h-60 max-w-none overflow-y-auto prose-theme wrap-anywhere"
        v-html="renderMarkdown(note.content)"
      ></div>
      <div class="-ml-2 flex gap-1">
        <button type="button" class="icon-button" @click="$emit('changeNote', note)">
          {{ translate('Edit') }}
        </button>
        <button type="button" class="icon-button" @click="confirmDeletion(note.id)">
          {{ translate('Delete') }}
        </button>
      </div>
    </article>
    <button
      v-if="selectedBookmarkId"
      type="button"
      class="button shadow-lg"
      :disabled="state.status === 'running'"
      @click="removeHighlight(selectedBookmarkId)"
    >
      {{ translate('Remove highlight') }}
    </button>
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
  </div>
</template>
