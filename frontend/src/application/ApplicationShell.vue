<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import { translate } from '../localization/translate'
import { accountState } from '../accounts/account'
import RecoveryCodeReminder from '../accounts/RecoveryCodeReminder.vue'
import { saveBeforeLeaving } from '../custom_tools/progress/saved_progress'
import CorrectionNotification from '../lesson_review/CorrectionNotification.vue'
import SearchBar from '../search/SearchBar.vue'

const route = useRoute()
const isLearning = computed(
  () => accountState.value.status === 'logged_in' && route.name !== 'account',
)
const isCodeUnsaved = computed(
  () =>
    accountState.value.status === 'logged_in' && !accountState.value.user.has_saved_recovery_code,
)
const destinations = [
  { name: 'home', label: 'Subjects' },
  { name: 'bookmarks', label: 'Bookmarks' },
  { name: 'tools', label: 'Tools' },
] as const

onMounted(() => window.addEventListener('pagehide', saveBeforeLeaving))
</script>

<template>
  <div class="flex h-dvh flex-col">
    <header
      v-if="isLearning"
      class="grid grid-cols-2 items-center gap-x-4 border-b border-border bg-surface px-bar-x sm:grid-cols-[1fr_minmax(0,var(--container-search))_1fr]"
    >
      <nav class="flex gap-5" :aria-label="translate('Main')">
        <RouterLink
          v-for="{ name, label } in destinations"
          :key="name"
          :to="{ name }"
          class="navigation-link"
          exact-active-class="border-accent! text-content!"
        >
          {{ translate(label) }}
        </RouterLink>
      </nav>
      <SearchBar class="order-last col-span-2 pb-2 sm:order-none sm:col-span-1 sm:pb-0" />
      <RouterLink
        :to="{ name: 'settings' }"
        class="navigation-link justify-self-end"
        exact-active-class="border-accent! text-content!"
      >
        {{ translate('Settings') }}
      </RouterLink>
    </header>
    <RecoveryCodeReminder v-if="isLearning && isCodeUnsaved" />
    <RouterView v-slot="{ Component }">
      <component :is="Component" :key="route.path" class="min-h-0 flex-1 overflow-y-auto" />
    </RouterView>
    <CorrectionNotification v-if="isLearning" />
  </div>
</template>
