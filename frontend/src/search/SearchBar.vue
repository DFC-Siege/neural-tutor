<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from 'vue'
import { useRouter } from 'vue-router'
import { describeError } from '../server/request'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { locateLesson, searchLessons, type SearchResults } from './search'

type SearchState =
  | { status: 'idle' }
  | { status: 'found'; results: SearchResults }
  | { status: 'failed'; message: string }

const typingDelayInMilliseconds = 150

const router = useRouter()
const root = useTemplateRef<HTMLElement>('root')
const input = useTemplateRef('input')
const text = ref('')
const isOpen = ref(false)
const state = ref<SearchState>({ status: 'idle' })
const isNothingFound = computed(
  () =>
    state.value.status === 'found' &&
    state.value.results.subjects.length + state.value.results.lessons.length === 0,
)
let abortController = new AbortController()
let typingTimer: number | undefined

watch(text, () => {
  window.clearTimeout(typingTimer)
  abortController.abort()
  if (text.value.trim() === '') {
    state.value = { status: 'idle' }
    return
  }
  isOpen.value = true
  typingTimer = window.setTimeout(search, typingDelayInMilliseconds)
})

const removeNavigationHook = router.afterEach(() => (isOpen.value = false))

onMounted(() => {
  document.addEventListener('keydown', focusOnShortcut)
  document.addEventListener('pointerdown', closeWhenOutside)
})

onBeforeUnmount(() => {
  window.clearTimeout(typingTimer)
  abortController.abort()
  removeNavigationHook()
  document.removeEventListener('keydown', focusOnShortcut)
  document.removeEventListener('pointerdown', closeWhenOutside)
})

async function search() {
  abortController = new AbortController()
  const { signal } = abortController
  try {
    const results = await searchLessons(text.value, signal)
    state.value = { status: 'found', results }
  } catch (error) {
    if (!signal.aborted) {
      state.value = { status: 'failed', message: describeError(error) }
    }
  }
}

function focusOnShortcut(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault()
    input.value?.select()
  }
}

function closeWhenOutside({ target }: PointerEvent) {
  if (!(target instanceof Node && root.value?.contains(target))) {
    isOpen.value = false
  }
}

function close() {
  isOpen.value = false
  input.value?.blur()
}

function moveFocus(distance: 1 | -1) {
  const stops = [...(root.value?.querySelectorAll<HTMLElement>('input, a') ?? [])]
  const currentIndex = stops.findIndex((stop) => stop === document.activeElement)
  stops[currentIndex + distance]?.focus()
}

function openFirstResult() {
  root.value?.querySelector<HTMLElement>('a')?.click()
}
</script>

<template>
  <div
    ref="root"
    role="search"
    class="relative w-search max-w-1/2"
    @keydown.esc="close"
    @keydown.down.prevent="moveFocus(1)"
    @keydown.up.prevent="moveFocus(-1)"
  >
    <input
      ref="input"
      v-model="text"
      type="search"
      class="text-field w-full"
      placeholder="Search your lessons"
      aria-label="Search your lessons"
      title="Shortcut: Ctrl K"
      autocomplete="off"
      @focus="isOpen = true"
      @keydown.enter="openFirstResult"
    />
    <div
      v-if="isOpen && state.status !== 'idle'"
      class="fixed inset-x-2 z-20 mt-1 max-h-(--size-media) overflow-y-auto rounded-control border border-border bg-surface p-2 shadow-lg sm:absolute sm:inset-x-auto sm:right-0 sm:w-form"
    >
      <p v-if="state.status === 'failed'" class="p-2 text-error" role="alert">{{ state.message }}</p>
      <p v-else-if="isNothingFound" class="p-2 text-muted">Nothing found.</p>
      <template v-else>
        <RouterLink
          v-for="{ id, title, summary } in state.results.subjects"
          :key="id"
          class="block rounded-control p-2 hover:bg-background focus:bg-background"
          :to="{ name: 'subject', params: { subjectId: id } }"
          @click="isOpen = false"
        >
          <strong>{{ title }}</strong>
          <span class="line-clamp-1 text-sm text-muted">{{ summary }}</span>
        </RouterLink>
        <RouterLink
          v-for="lesson in state.results.lessons"
          :key="lesson.inquiry_id"
          class="block rounded-control p-2 hover:bg-background focus:bg-background"
          :to="locateLesson(lesson)"
          @click="isOpen = false"
        >
          <small class="text-muted">{{ lesson.subject_title }}</small>
          <InlineMarkdown class="line-clamp-1 font-semibold" :text="lesson.question" />
          <InlineMarkdown class="line-clamp-2 text-sm text-muted" :text="lesson.excerpt" />
        </RouterLink>
      </template>
    </div>
  </div>
</template>
