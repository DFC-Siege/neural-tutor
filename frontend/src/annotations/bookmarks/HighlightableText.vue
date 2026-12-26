<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef, watchPostEffect } from 'vue'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import { addBookmark, bookmarks, deleteBookmark } from './bookmark'
import { markBookmarks, readSelectedRange } from './highlight_marks'
import { extendOverOverlaps, trimRange, type TextRange } from './text_range'

const props = defineProps<{ inquiryId: string; html: string }>()

type ToolbarPosition = { left: string; top: string }
type Toolbar =
  | { status: 'hidden' }
  | { status: 'text_selected'; range: TextRange; position: ToolbarPosition }
  | { status: 'bookmark_selected'; bookmarkId: string; position: ToolbarPosition }

const selectionDelayInMilliseconds = 200

const { state, runAction } = useServerAction()
const root = useTemplateRef('root')
const textContainer = useTemplateRef('textContainer')
const toolbar = ref<Toolbar>({ status: 'hidden' })
const inquiryBookmarks = computed(() =>
  bookmarks.value.filter(({ inquiry_id }) => inquiry_id === props.inquiryId),
)
let selectionTimer: number | undefined

watchPostEffect(() => {
  if (textContainer.value !== null) {
    textContainer.value.innerHTML = props.html
    markBookmarks(textContainer.value, inquiryBookmarks.value)
  }
})

onMounted(() => {
  document.addEventListener('selectionchange', scheduleSelectionCheck)
  document.addEventListener('pointerdown', hideWhenOutside)
})

onBeforeUnmount(() => {
  window.clearTimeout(selectionTimer)
  document.removeEventListener('selectionchange', scheduleSelectionCheck)
  document.removeEventListener('pointerdown', hideWhenOutside)
})

function scheduleSelectionCheck() {
  window.clearTimeout(selectionTimer)
  selectionTimer = window.setTimeout(showSelection, selectionDelayInMilliseconds)
}

function showSelection() {
  const container = textContainer.value
  const selectedRange = container === null ? undefined : readSelectedRange(container)
  if (container === null || selectedRange === undefined) {
    if (toolbar.value.status === 'text_selected') {
      hideToolbar()
    }
    return
  }
  const range = trimRange(container.textContent ?? '', selectedRange)
  const selectionRectangle = window.getSelection()?.getRangeAt(0).getBoundingClientRect()
  if (range.start_position < range.end_position && selectionRectangle !== undefined) {
    const position = placeBelow(selectionRectangle)
    toolbar.value = { status: 'text_selected', range, position }
  }
}

function selectBookmark(event: Event) {
  const mark = event.target instanceof Element ? event.target.closest('mark') : null
  const bookmarkId = mark?.dataset.bookmarkId
  const isSelectingText = window.getSelection()?.isCollapsed === false
  if (mark && bookmarkId !== undefined && !isSelectingText) {
    const position = placeBelow(mark.getBoundingClientRect())
    toolbar.value = { status: 'bookmark_selected', bookmarkId, position }
  }
}

function placeBelow({ left, bottom }: DOMRect): ToolbarPosition {
  const rootRectangle = root.value?.getBoundingClientRect() ?? new DOMRect()
  return {
    left: `clamp(0px, ${left - rootRectangle.left}px, 100% - var(--container-toolbar))`,
    top: `${bottom - rootRectangle.top}px`,
  }
}

function hideWhenOutside({ target }: PointerEvent) {
  if (!(target instanceof Element && target.closest('[role="toolbar"]'))) {
    hideToolbar()
  }
}

function hideToolbar() {
  toolbar.value = { status: 'hidden' }
}

function highlight(selectedRange: TextRange) {
  const range = extendOverOverlaps(selectedRange, inquiryBookmarks.value)
  const text = textContainer.value?.textContent ?? ''
  const quote = text.slice(range.start_position, range.end_position)
  return runAction(async () => {
    await addBookmark(props.inquiryId, { ...range, quote })
    window.getSelection()?.removeAllRanges()
    hideToolbar()
  })
}

function removeHighlight(bookmarkId: string) {
  return runAction(async () => {
    await deleteBookmark(bookmarkId)
    hideToolbar()
  })
}
</script>

<template>
  <div ref="root" class="relative">
    <div
      ref="textContainer"
      class="prose max-w-none prose-theme prose-headings:mt-6 prose-headings:mb-2 prose-headings:text-lg wrap-anywhere prose-pre:rounded-control prose-code:before:content-none prose-code:after:content-none"
      @click="selectBookmark"
      @keydown.enter="selectBookmark"
    ></div>
    <div
      v-if="toolbar.status !== 'hidden'"
      role="toolbar"
      aria-label="Selected text"
      class="absolute z-10 mt-1 w-toolbar select-none"
      :style="toolbar.position"
      @pointerdown.prevent
    >
      <button
        v-if="toolbar.status === 'text_selected'"
        type="button"
        class="button shadow-lg"
        :disabled="state.status === 'running'"
        @click="highlight(toolbar.range)"
      >
        <span class="text-highlight" aria-hidden="true">★</span> Highlight
      </button>
      <button
        v-else
        type="button"
        class="button shadow-lg"
        :disabled="state.status === 'running'"
        @click="removeHighlight(toolbar.bookmarkId)"
      >
        Remove highlight
      </button>
    </div>
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
  </div>
</template>
