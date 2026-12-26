<script setup lang="ts">
import { masteryDescriptions } from '../knowledge_graph/knowledge_overview'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import SpeakButton from './SpeakButton.vue'
import { deleteWord, type Word } from './word'

defineProps<{ words: Word[] }>()

const { state, runAction } = useServerAction()
</script>

<template>
  <div class="grid gap-3">
    <ActionFeedback :state="state" running-message="One moment…" />
    <ul class="grid gap-4">
      <li v-for="word in words" :key="word.id" class="flex items-start gap-3">
        <SpeakButton :text="word.term" :language-code="word.language_code" />
        <div class="flex-1">
          <strong :lang="word.language_code">{{ word.term }}</strong> · {{ word.translation }}
          <p class="text-sm text-muted">
            <span :lang="word.language_code">{{ word.example }}</span>
            {{ word.example_translation }}
          </p>
        </div>
        <small class="py-1 text-muted">{{ masteryDescriptions[word.level] }}</small>
        <button type="button" class="icon-button" @click="runAction(() => deleteWord(word.id))">
          Remove
        </button>
      </li>
    </ul>
  </div>
</template>
