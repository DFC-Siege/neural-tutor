<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { renderMarkdown } from '../user_interface/markdown'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import NoteEditor from './NoteEditor.vue'
import { addNote, changeNote, deleteNote, loadNotes, type Note } from './note'

const props = defineProps<{ subjectId: string }>()

const { state, runAction } = useServerAction()
const notes = ref<Note[]>([])
const editedNoteId = ref<string>()

onMounted(() => runAction(reloadNotes))

async function reloadNotes() {
  notes.value = await loadNotes(props.subjectId)
}

function add(content: string) {
  return runAction(async () => {
    await addNote(props.subjectId, content)
    await reloadNotes()
  })
}

function change(noteId: string, content: string) {
  return runAction(async () => {
    await changeNote(noteId, content)
    await reloadNotes()
    editedNoteId.value = undefined
  })
}

function confirmDeletion(noteId: string) {
  if (window.confirm('Delete this note?')) {
    return runAction(async () => {
      await deleteNote(noteId)
      await reloadNotes()
    })
  }
}
</script>

<template>
  <section class="grid gap-6">
    <article v-for="note in notes" :key="note.id" class="min-w-0 rounded-control border border-border bg-surface p-content">
      <NoteEditor
        v-if="note.id === editedNoteId"
        :initial-content="note.content"
        :is-disabled="state.status === 'running'"
        :cancel="() => (editedNoteId = undefined)"
        :save="(content) => change(note.id, content)"
      />
      <template v-else>
        <div class="prose max-w-none prose-theme wrap-anywhere" v-html="renderMarkdown(note.content)"></div>
        <div class="mt-3 flex gap-2 text-sm">
          <button
            v-if="editedNoteId === undefined"
            type="button"
            class="icon-button"
            @click="editedNoteId = note.id"
          >
            Edit
          </button>
          <button type="button" class="icon-button" @click="confirmDeletion(note.id)">Delete</button>
        </div>
      </template>
    </article>
    <NoteEditor
      v-show="editedNoteId === undefined"
      initial-content=""
      :is-disabled="state.status === 'running'"
      :save="add"
    />
    <ActionFeedback :state="state" running-message="One moment…" />
  </section>
</template>
