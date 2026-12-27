<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import QuizPanel from '../../assessment/QuizPanel.vue'
import { useServerAction } from '../../server/server_action'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'
import LessonView from '../LessonView.vue'
import type { SubjectDetails } from '../subject'
import {
  changeChapterState,
  describeDifficulties,
  openChapter,
  type Chapter,
  type LearningPlan,
} from './learning_plan'
import PlanForm from './PlanForm.vue'

const props = defineProps<{
  subject: SubjectDetails
  plan: LearningPlan
  chapter: Chapter
  isVisible: boolean
  reloadSubject: () => Promise<void>
}>()

const router = useRouter()
const { state, runAction } = useServerAction()
const difficultQuestions = ref<string[]>([])
const isChangingPlan = ref(false)
const inquiries = computed(() =>
  props.subject.inquiries.filter(({ chapter_id }) => chapter_id === props.chapter.id),
)
const chapterIndex = computed(() => props.plan.chapters.indexOf(props.chapter))
const nextChapter = computed(() => props.plan.chapters[chapterIndex.value + 1])
const planLocation = computed(() => ({ name: 'subject', params: { subjectId: props.subject.id } }))

function toggleUnderstood() {
  const state = props.chapter.state === 'understood' ? 'open' : 'understood'
  return runAction(async () => {
    await changeChapterState(props.chapter.id, state)
    await props.reloadSubject()
  })
}

function finishTest(questions: string[]) {
  difficultQuestions.value = questions
  return runAction(props.reloadSubject)
}
</script>

<template>
  <LessonView
    :subject-id="subject.id"
    :inquiries="inquiries"
    :is-visible="isVisible"
    opens-at-last-part
    :reload-subject="reloadSubject"
    start-label="Teach me this chapter"
    :start="(cancellation) => openChapter(subject.id, chapter.id, cancellation)"
  >
    <template #introduction>
      <header class="mb-6 grid gap-1">
        <RouterLink class="text-link text-sm justify-self-start" :to="planLocation">
          ← All chapters
        </RouterLink>
        <h2 v-if="inquiries.length === 0" class="text-2xl font-bold wrap-anywhere">
          <InlineMarkdown :text="chapter.title" />
        </h2>
        <p class="text-sm text-muted">
          Chapter {{ chapterIndex + 1 }} of {{ plan.chapters.length }} ·
          <InlineMarkdown :text="chapter.goal" />
        </p>
      </header>
    </template>

    <section v-if="inquiries.length > 0" class="mt-4 grid gap-4 border-t border-border pt-6">
      <h2 class="section-title">Do you understand it?</h2>
      <QuizPanel :subject-id="subject.id" :chapter-id="chapter.id" @completed="finishTest" />
      <template v-if="difficultQuestions.length > 0">
        <PlanForm
          v-if="isChangingPlan"
          :subject-id="subject.id"
          :current-wish="describeDifficulties(plan.wish, difficultQuestions)"
          @planned="router.push(planLocation)"
          @close="isChangingPlan = false"
        />
        <button
          v-else
          type="button"
          class="button justify-self-start"
          @click="isChangingPlan = true"
        >
          Adapt my plan to what was hard
        </button>
      </template>
    </section>
    <ActionFeedback :state="state" running-message="Saving…" />
    <nav class="my-6 flex flex-wrap items-center gap-2" aria-label="Chapter">
      <button
        type="button"
        class="button"
        :aria-pressed="chapter.state === 'understood'"
        :disabled="state.status === 'running'"
        @click="toggleUnderstood"
      >
        {{ chapter.state === 'understood' ? '✓ Understood' : 'I understand this' }}
      </button>
      <RouterLink
        v-if="nextChapter"
        class="button"
        :to="{ name: 'chapter', params: { subjectId: subject.id, chapterId: nextChapter.id } }"
      >
        Next: <InlineMarkdown :text="nextChapter.title" /> →
      </RouterLink>
    </nav>
  </LessonView>
</template>
