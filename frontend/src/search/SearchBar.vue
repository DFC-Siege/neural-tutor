<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from 'vue'
import { useRouter } from 'vue-router'
import { translate } from '../localization/translate'
import { describeQuestion } from '../learning/inquiries/inquiry'
import { locateLesson } from '../knowledge_graph/lesson_location'
import { describeError } from '../server/request'
import InlineMarkdown from '../user_interface/InlineMarkdown.vue'
import { removeLinks, searchLessons, type SearchResults } from './search'

type SearchState =
  | { status: 'idle' }
  | { status: 'found'; searchedText: string; results: SearchResults }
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
  window.clearTimeout(typingTimer)
  abortController.abort()
  abortController = new AbortController()
  const { signal } = abortController
  const searchedText = text.value
  try {
    const results = await searchLessons(searchedText, signal)
    state.value = { status: 'found', searchedText, results }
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

function hasCurrentResults() {
  return state.value.status === 'found' && state.value.searchedText === text.value
}

async function openFirstResult() {
  if (text.value.trim() !== '' && !hasCurrentResults()) {
    await search()
    await nextTick()
  }
  if (hasCurrentResults()) {
    root.value?.querySelector<HTMLElement>('a')?.click()
  }
}

function handleKey(event: KeyboardEvent) {
  if (event.isComposing) {
    return
  }
  if (event.key === 'Escape') {
    close()
  } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault()
    moveFocus(event.key === 'ArrowDown' ? 1 : -1)
  } else if (event.key === 'Enter' && event.target === input.value) {
    return openFirstResult()
  }
}

function closeWhenFocusLeaves({ relatedTarget }: FocusEvent) {
  if (relatedTarget instanceof Node && !root.value?.contains(relatedTarget)) {
    isOpen.value = false
  }
}
</script>

<template>
  <div
    ref="root"
    role="search"
    class="relative"
    @keydown="handleKey"
    @focusout="closeWhenFocusLeaves"
  >
    <input
      ref="input"
      v-model="text"
      type="search"
      class="text-field w-full"
      :placeholder="translate('Search your lessons')"
      :aria-label="translate('Search your lessons')"
      :title="translate('Shortcut: Ctrl K')"
      autocomplete="off"
      @focus="isOpen = true"
    />
    <div
      v-if="isOpen && state.status !== 'idle'"
      class="fixed inset-x-2 z-20 mt-1 max-h-(--size-media) overflow-y-auto rounded-control border border-border bg-surface p-2 shadow-lg sm:absolute sm:inset-x-auto sm:left-1/2 sm:w-form sm:-translate-x-1/2"
    >
      <p v-if="state.status === 'failed'" class="p-2 text-error" role="alert">
        {{ state.message }}
      </p>
      <p v-else-if="isNothingFound" class="p-2 text-muted">{{ translate('Nothing found.') }}</p>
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
          <InlineMarkdown
            class="line-clamp-1 font-semibold"
            :text="describeQuestion(lesson.question)"
          />
          <InlineMarkdown
            class="line-clamp-2 text-sm text-muted"
            :text="removeLinks(lesson.excerpt)"
          />
        </RouterLink>
      </template>
    </div>
  </div>
</template>
