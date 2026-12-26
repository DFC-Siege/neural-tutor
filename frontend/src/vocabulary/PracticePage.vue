<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useServerAction } from '../server/server_action'
import ActionFeedback from '../user_interface/ActionFeedback.vue'
import { useKeyboardShortcuts } from '../user_interface/keyboard_shortcuts'
import SpeakButton from './SpeakButton.vue'
import { dueWords, reloadWords, reviewWord, words, type Recall } from './word'
import WordList from './WordList.vue'

const { state, runAction } = useServerAction()
const isAnswerVisible = ref(false)
const currentWord = computed(() => dueWords.value[0])

onMounted(() => runAction(reloadWords))
watch(
  () => currentWord.value?.id,
  () => (isAnswerVisible.value = false),
)
useKeyboardShortcuts({
  ' ': () => (isAnswerVisible.value = true),
  '1': () => answer('forgotten'),
  '2': () => answer('remembered'),
})

function answer(recall: Recall) {
  const word = currentWord.value
  if (word !== undefined && isAnswerVisible.value) {
    return runAction(() => reviewWord(word.id, recall))
  }
}
</script>

<template>
  <main>
    <div class="page grid gap-8">
      <h1 class="page-title">Practice</h1>
      <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
      <section
        v-if="currentWord"
        class="grid justify-items-center gap-4 rounded-control border border-border bg-surface p-8 text-center"
      >
        <small class="text-muted">{{ dueWords.length }} to go</small>
        <div class="flex items-center gap-2">
          <span class="text-3xl font-bold" :lang="currentWord.language_code">{{ currentWord.term }}</span>
          <SpeakButton :text="currentWord.term" :language-code="currentWord.language_code" />
        </div>
        <template v-if="isAnswerVisible">
          <p class="text-xl">{{ currentWord.translation }}</p>
          <p class="text-muted">{{ currentWord.pronunciation }}</p>
          <p>
            <span :lang="currentWord.language_code">{{ currentWord.example }}</span
            ><br />
            <span class="text-muted">{{ currentWord.example_translation }}</span>
          </p>
          <div class="flex gap-2">
            <button type="button" class="button" title="Shortcut: 1" @click="answer('forgotten')">
              I forgot
            </button>
            <button type="button" class="primary-button" title="Shortcut: 2" @click="answer('remembered')">
              I knew it
            </button>
          </div>
        </template>
        <button
          v-else
          type="button"
          class="primary-button"
          title="Shortcut: Space"
          @click="isAnswerVisible = true"
        >
          Show the answer
        </button>
      </section>
      <p v-else-if="words.length > 0">You are done for now. Words come back when it is time.</p>
      <p v-else-if="state.status !== 'running'" class="text-muted">
        Learn a language, like “Basic Spanish greetings”, and its words appear here to practice.
      </p>
      <section v-if="words.length > 0" class="grid gap-4">
        <h2 class="section-title">All your words</h2>
        <WordList :words="words" />
      </section>
    </div>
  </main>
</template>
