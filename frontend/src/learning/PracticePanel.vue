<script setup lang="ts">
import { computed } from 'vue'
import QuizPanel from '../assessment/QuizPanel.vue'
import { practiceCards } from '../practice/practice_card'
import PracticeCardList from '../practice/PracticeCardList.vue'
import PracticeSession from '../practice/PracticeSession.vue'

const props = defineProps<{ subjectId: string }>()
defineEmits<{ tested: [] }>()

const subjectCards = computed(() =>
  practiceCards.value.filter(({ subject_id }) => subject_id === props.subjectId),
)
</script>

<template>
  <div class="grid gap-10">
    <section class="grid gap-4">
      <h2 class="section-title">Cards</h2>
      <template v-if="subjectCards.length > 0">
        <PracticeSession :subject-id="subjectId" />
        <details>
          <summary class="cursor-pointer text-muted">All cards ({{ subjectCards.length }})</summary>
          <PracticeCardList class="mt-4" :cards="subjectCards" />
        </details>
      </template>
      <p v-else class="text-muted">
        Lessons add cards when there is something to remember. You can also ask for them, like “Give
        me the key terms to practice”.
      </p>
    </section>
    <section class="grid gap-4">
      <h2 class="section-title">Test yourself</h2>
      <QuizPanel :subject-id="subjectId" @completed="$emit('tested')" />
    </section>
  </div>
</template>
