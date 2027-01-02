<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { translate } from '../../localization/translate'
import { useServerAction } from '../../server/server_action'
import { loadSources, type Source } from '../../sources/source'
import ActionFeedback from '../../user_interface/ActionFeedback.vue'
import InlineMarkdown from '../../user_interface/InlineMarkdown.vue'
import ChapterEditor from './ChapterEditor.vue'
import { findNextChapter, removePlan, type LearningPlan } from './learning_plan'
import ContinuationForm from './ContinuationForm.vue'
import PlanForm from './PlanForm.vue'

const props = defineProps<{
  subjectId: string
  subjectTitle: string
  plan: LearningPlan
  reloadSubject: () => Promise<void>
}>()

type PlanMode = 'reading' | 'changing_wish' | 'editing_chapters' | 'continuing'

const router = useRouter()
const { state, runAction } = useServerAction()
const mode = ref<PlanMode>('reading')
const curricula = ref<Source[]>([])
const nextChapter = computed(() => findNextChapter(props.plan.chapters))

onMounted(() => runAction(reloadCurricula))

async function reloadCurricula() {
  const sources = await loadSources(props.subjectId)
  curricula.value = sources.filter(({ purpose }) => purpose === 'curriculum')
}

function showChangedPlan() {
  return runAction(async () => {
    await Promise.all([props.reloadSubject(), reloadCurricula()])
    mode.value = 'reading'
  })
}

function openNewPlan(subjectId: string) {
  return router.push({ name: 'subject', params: { subjectId } })
}

function confirmRemoval() {
  if (window.confirm(translate('Remove this plan? Lessons you opened are kept.'))) {
    return runAction(async () => {
      await removePlan(props.subjectId)
      await props.reloadSubject()
    })
  }
}
</script>

<template>
  <section class="grid gap-6">
    <ActionFeedback :state="state" :running-message="translate('One moment…')" />
    <PlanForm
      v-if="mode === 'changing_wish'"
      :subject-id="subjectId"
      :current-wish="plan.wish"
      @planned="showChangedPlan"
      @close="mode = 'reading'"
    />
    <ContinuationForm
      v-else-if="mode === 'continuing'"
      :subject-id="subjectId"
      :subject-title="subjectTitle"
      :plan="plan"
      @extended="showChangedPlan"
      @started="openNewPlan"
      @close="mode = 'reading'"
    />
    <ChapterEditor
      v-else-if="mode === 'editing_chapters'"
      :subject-id="subjectId"
      :chapters="plan.chapters"
      @saved="showChangedPlan"
      @close="mode = 'reading'"
    />
    <template v-else>
      <p>{{ plan.approach }}</p>
      <RouterLink
        v-if="nextChapter"
        class="primary-button justify-self-start"
        :to="{ name: 'chapter', params: { subjectId, chapterId: nextChapter.id } }"
      >
        {{ nextChapter.has_lesson ? translate('Continue with') : translate('Start with') }}
        <InlineMarkdown :text="nextChapter.title" />
      </RouterLink>
      <div v-else class="grid justify-items-start gap-2">
        <p v-if="plan.chapters.length > 0">
          {{ translate('You understand every chapter of this plan.') }}
        </p>
        <button type="button" class="primary-button" @click="mode = 'continuing'">
          {{ translate('Continue from here') }}
        </button>
      </div>
      <ol class="grid gap-4">
        <li v-for="(chapter, index) in plan.chapters" :key="chapter.id" class="flex gap-3">
          <span class="w-6 shrink-0 text-right text-muted">{{ index + 1 }}</span>
          <div class="min-w-0 wrap-anywhere">
            <RouterLink
              class="font-semibold hover:text-accent"
              :to="{ name: 'chapter', params: { subjectId, chapterId: chapter.id } }"
            >
              <InlineMarkdown :text="chapter.title" />
            </RouterLink>
            <small v-if="chapter.state === 'understood'" class="ml-2 text-accent">
              {{ translate('✓ Understood') }}
            </small>
            <small v-else-if="chapter.has_lesson" class="ml-2 text-muted">{{
              translate('Opened')
            }}</small>
            <p class="text-sm text-muted"><InlineMarkdown :text="chapter.goal" /></p>
          </div>
        </li>
      </ol>
      <p class="text-sm text-muted">
        {{
          translate(
            'This plan is only a guide. Open any chapter, skip what you like, or change it.',
          )
        }}
      </p>
      <div class="flex flex-wrap gap-2">
        <button v-if="nextChapter" type="button" class="button" @click="mode = 'continuing'">
          {{ translate('Continue from here') }}
        </button>
        <button type="button" class="button" @click="mode = 'changing_wish'">
          {{ translate('Change what I want to learn') }}
        </button>
        <button type="button" class="button" @click="mode = 'editing_chapters'">
          {{ translate('Edit chapters') }}
        </button>
        <button type="button" class="icon-button" @click="confirmRemoval">
          {{ translate('Remove the plan') }}
        </button>
      </div>
      <p v-if="curricula.length > 0" class="text-sm text-muted">
        {{ translate('Compared with how others teach it:') }}
        <template v-for="({ id, title, origin }, index) in curricula" :key="id">
          <template v-if="index > 0">, </template>
          <a
            v-if="origin.kind !== 'text'"
            class="text-link"
            :href="origin.url"
            target="_blank"
            rel="noreferrer"
            >{{ title }}</a
          >
        </template>
      </p>
    </template>
  </section>
</template>
