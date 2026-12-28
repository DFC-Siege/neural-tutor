<script setup lang="ts">
import { computed } from 'vue'
import { translate } from '../localization/translate'
import QuizPanel from '../assessment/QuizPanel.vue'
import CardPractice from '../practice/CardPractice.vue'
import { practiceCards } from '../practice/practice_card'

const props = defineProps<{ subjectId: string }>()
defineEmits<{ tested: [] }>()

const subjectCards = computed(() =>
  practiceCards.value.filter(({ subject_id }) => subject_id === props.subjectId),
)
</script>

<template>
  <div class="grid gap-10">
    <section class="grid gap-4">
      <h2 class="section-title">{{ translate('Cards') }}</h2>
      <CardPractice v-if="subjectCards.length > 0" :subject-id="subjectId" :cards="subjectCards" />
      <p v-else class="text-muted">
        {{
          translate(
            'Lessons add cards when there is something to remember. You can also ask for them, like “Give me the key terms to practice”.',
          )
        }}
      </p>
    </section>
    <section class="grid gap-4">
      <h2 class="section-title">{{ translate('Test yourself') }}</h2>
      <QuizPanel :subject-id="subjectId" @completed="$emit('tested')" />
    </section>
  </div>
</template>
