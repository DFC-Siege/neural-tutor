<script setup lang="ts">
import { ref } from 'vue'
import { translate } from '../../localization/translate'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import { moveChapter, saveChapters, type Chapter, type EditedChapter } from './learning_plan'

const props = defineProps<{ subjectId: string; chapters: Chapter[] }>()
const emit = defineEmits<{ saved: []; close: [] }>()

const { state, runAction } = useServerAction()
const editedChapters = ref<EditedChapter[]>(props.chapters.map((chapter) => ({ ...chapter })))

function addChapter() {
  editedChapters.value.push({ id: null, title: '', goal: '', state: 'open' })
}

function submit() {
  return runAction(async () => {
    await saveChapters(props.subjectId, editedChapters.value)
    emit('saved')
  })
}
</script>

<template>
  <form class="grid gap-5" @submit.prevent="submit">
    <ol class="grid gap-4">
      <li v-for="(chapter, index) in editedChapters" :key="index" class="flex items-start gap-2">
        <div class="grid min-w-0 flex-1 gap-1">
          <input
            v-model="chapter.title"
            class="text-field font-semibold"
            :aria-label="translate('Title of chapter {number}', { number: index + 1 })"
            :placeholder="translate('Title')"
            maxlength="200"
            required
          />
          <textarea
            v-model="chapter.goal"
            class="text-field text-sm"
            :aria-label="translate('Goal of chapter {number}', { number: index + 1 })"
            :placeholder="translate('What do you want to understand after this?')"
            maxlength="1000"
            rows="2"
          ></textarea>
        </div>
        <div class="grid">
          <button
            type="button"
            class="icon-button"
            :aria-label="translate('Move chapter {number} up', { number: index + 1 })"
            :disabled="index === 0"
            @click="editedChapters = moveChapter(editedChapters, index, -1)"
          >
            ↑
          </button>
          <button
            type="button"
            class="icon-button"
            :aria-label="translate('Move chapter {number} down', { number: index + 1 })"
            :disabled="index === editedChapters.length - 1"
            @click="editedChapters = moveChapter(editedChapters, index, 1)"
          >
            ↓
          </button>
        </div>
        <button
          type="button"
          class="icon-button"
          :aria-label="translate('Remove chapter {number}', { number: index + 1 })"
          @click="editedChapters.splice(index, 1)"
        >
          {{ translate('Remove') }}
        </button>
      </li>
    </ol>
    <button type="button" class="button justify-self-start" @click="addChapter">
      {{ translate('Add a chapter') }}
    </button>
    <p class="text-sm text-muted">
      {{ translate('Lessons of a removed chapter are kept below the plan.') }}
    </p>
    <div class="flex gap-2">
      <button type="submit" class="primary-button" :disabled="state.status === 'running'">
        {{ translate('Save') }}
      </button>
      <button type="button" class="button" @click="$emit('close')">
        {{ translate('Cancel') }}
      </button>
    </div>
    <ActionFeedback :state="state" :running-message="translate('Saving…')" />
  </form>
</template>
