<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef, watchPostEffect } from 'vue'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import { addBookmark, bookmarks } from '../bookmarks/bookmark'
import { hasPassage, reloadNotes, subjectNotes } from '../notes/note'
import {
  findAnnotationsAround,
  markPassages,
  readSelectedRange,
  type Annotation,
  type PassageMark,
} from '../passages/passage_marks'
import {
  extendOverOverlaps,
  isOverlapping,
  locatePassage,
  trimRange,
  type Passage,
  type TextRange,
} from '../passages/text_range'
import PassageNoteEditor, { type NoteDraft } from './PassageNoteEditor.vue'
import SelectedAnnotation from './SelectedAnnotation.vue'
import SelectionToolbar from './SelectionToolbar.vue'

const props = defineProps<{ subjectId: string; inquiryId: string; html: string }>()

type PopupPosition = { left: string; top: string }
type Popup =
  | { status: 'hidden' }
  | { status: 'text_selected'; passage: Passage; position: PopupPosition }
  | { status: 'annotations_selected'; annotations: Annotation[]; position: PopupPosition }
  | { status: 'writing_note'; draft: NoteDraft; position: PopupPosition }

const selectionDelayInMilliseconds = 200

const { state, runAction } = useServerAction()
const root = useTemplateRef('root')
const textContainer = useTemplateRef('textContainer')
const popupElement = useTemplateRef('popupElement')
const popup = ref<Popup>({ status: 'hidden' })
const inquiryBookmarks = computed(() =>
  bookmarks.value.filter(({ inquiry_id }) => inquiry_id === props.inquiryId),
)
const inquiryNotes = computed(() =>
  subjectNotes.value
    .filter(hasPassage)
    .filter(({ passage }) => passage.inquiry_id === props.inquiryId),
)
const marks = computed<PassageMark[]>(() => [
  ...inquiryBookmarks.value.map((bookmark) => ({ ...bookmark, kind: 'bookmark' as const })),
  ...inquiryNotes.value.map(({ id, passage }) => ({ ...passage, id, kind: 'note' as const })),
])
let selectionTimer: number | undefined

watchPostEffect(() => {
  if (textContainer.value !== null) {
    textContainer.value.innerHTML = props.html
    markPassages(textContainer.value, marks.value)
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
  if (container === null || popup.value.status === 'writing_note') {
    return
  }
  const selectedRange = readSelectedRange(container)
  if (selectedRange === undefined) {
    if (popup.value.status === 'text_selected') {
      hidePopup()
    }
    return
  }
  const range = trimRange(container.textContent ?? '', selectedRange)
  const selectionRectangle = window.getSelection()?.getRangeAt(0).getBoundingClientRect()
  if (range.start_position < range.end_position && selectionRectangle !== undefined) {
    const position = placeBelow(selectionRectangle)
    popup.value = { status: 'text_selected', passage: quotePassage(range), position }
  }
}

function selectAnnotation({ target }: Event) {
  const mark = target instanceof Element ? target.closest('mark') : null
  const isSelectingText = window.getSelection()?.isCollapsed === false
  if (mark !== null && !isSelectingText && popup.value.status !== 'writing_note') {
    const position = placeBelow(mark.getBoundingClientRect())
    const annotations = findAnnotationsAround(mark)
    popup.value = { status: 'annotations_selected', annotations, position }
  }
}

function quotePassage(range: TextRange): Passage {
  const text = textContainer.value?.textContent ?? ''
  return { ...range, quote: text.slice(range.start_position, range.end_position) }
}

function placeBelow({ left, bottom }: DOMRect): PopupPosition {
  const rootRectangle = root.value?.getBoundingClientRect() ?? new DOMRect()
  const largestLeft = 'max(0px, 100% - var(--container-popup))'
  return {
    left: `clamp(0px, ${left - rootRectangle.left}px, ${largestLeft})`,
    top: `${bottom - rootRectangle.top}px`,
  }
}

function hideWhenOutside({ target }: PointerEvent) {
  const isInside = target instanceof Node && popupElement.value?.contains(target)
  if (!isInside && popup.value.status !== 'writing_note') {
    hidePopup()
  }
}

function hidePopup() {
  popup.value = { status: 'hidden' }
}

function highlight(passage: Passage) {
  const text = textContainer.value?.textContent ?? ''
  const touchedHighlights = inquiryBookmarks.value.flatMap((bookmark) => {
    const range = locatePassage(text, bookmark)
    return range && isOverlapping(range, passage) ? [{ id: bookmark.id, range }] : []
  })
  const range = extendOverOverlaps(
    passage,
    touchedHighlights.map(({ range }) => range),
  )
  const replacedBookmarkIds = touchedHighlights.map(({ id }) => id)
  return runAction(async () => {
    await addBookmark(props.inquiryId, quotePassage(range), replacedBookmarkIds)
    window.getSelection()?.removeAllRanges()
    hidePopup()
  })
}

function finishNote() {
  hidePopup()
  return runAction(() => reloadNotes(props.subjectId))
}

function writeNote(draft: NoteDraft) {
  if (popup.value.status !== 'hidden') {
    popup.value = { status: 'writing_note', draft, position: popup.value.position }
  }
}
</script>

<template>
  <div ref="root" class="relative">
    <div
      ref="textContainer"
      class="prose max-w-none prose-theme prose-headings:mt-6 prose-headings:mb-2 prose-headings:text-lg wrap-anywhere prose-pre:rounded-control prose-code:before:content-none prose-code:after:content-none"
      @click="selectAnnotation"
      @keydown.enter="selectAnnotation"
    ></div>
    <div
      v-if="popup.status !== 'hidden'"
      ref="popupElement"
      class="absolute z-10 mt-1 grid w-popup max-w-full gap-2"
      :style="popup.position"
    >
      <SelectionToolbar
        v-if="popup.status === 'text_selected'"
        :subject-id="subjectId"
        :selected-text="popup.passage.quote"
        :lesson-text="textContainer?.textContent ?? ''"
        :is-disabled="state.status === 'running'"
        @highlight="highlight(popup.passage)"
        @write-note="writeNote({ kind: 'new', passage: popup.passage })"
      />
      <PassageNoteEditor
        v-else-if="popup.status === 'writing_note'"
        :inquiry-id="inquiryId"
        :draft="popup.draft"
        @saved="finishNote"
        @close="hidePopup"
      />
      <SelectedAnnotation
        v-else
        :subject-id="subjectId"
        :annotations="popup.annotations"
        :notes="inquiryNotes"
        @change-note="(note) => writeNote({ kind: 'existing', note })"
        @close="hidePopup"
      />
    </div>
    <ActionFeedback v-if="state.status === 'failed'" :state="state" running-message="" />
  </div>
</template>
