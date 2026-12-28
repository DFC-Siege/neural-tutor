<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import { translate } from '../localization/translate'
import { accountState } from '../accounts/account'
import RecoveryCodeReminder from '../accounts/RecoveryCodeReminder.vue'
import { appearanceSaving } from '../appearance/account_appearance'
import { saveBeforeLeaving } from '../custom_tools/progress/saved_progress'
import CorrectionNotification from '../lesson_review/CorrectionNotification.vue'
import { cloudSettingsSaving } from '../subject_cloud/settings/cloud_settings'
import SearchBar from '../search/SearchBar.vue'
import GearIcon from '../user_interface/GearIcon.vue'
import ScrollableRow from '../user_interface/ScrollableRow.vue'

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

onMounted(() => {
  window.addEventListener('pagehide', saveBeforeLeaving)
  window.addEventListener('pagehide', appearanceSaving.saveBeforeLeaving)
  window.addEventListener('pagehide', cloudSettingsSaving.saveBeforeLeaving)
})
</script>

<template>
  <div class="flex h-dvh flex-col">
    <header
      v-if="isLearning"
      class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-4 border-b border-border bg-surface px-bar-x pt-2 sm:py-2 sm:grid-cols-[minmax(0,1fr)_minmax(0,var(--container-search))_minmax(0,1fr)]"
    >
      <ScrollableRow>
        <nav class="flex gap-5 whitespace-nowrap" :aria-label="translate('Main')">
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
      </ScrollableRow>
      <SearchBar class="order-last col-span-2 py-2 sm:order-none sm:col-span-1 sm:py-0" />
      <RouterLink
        :to="{ name: 'settings' }"
        class="navigation-link justify-self-end"
        exact-active-class="border-accent! text-content!"
        :aria-label="translate('Settings')"
        :title="translate('Settings')"
      >
        <GearIcon class="size-6" />
      </RouterLink>
    </header>
    <RecoveryCodeReminder v-if="isLearning && isCodeUnsaved" />
    <RouterView v-slot="{ Component }">
      <component :is="Component" :key="route.path" class="min-h-0 flex-1 overflow-y-auto" />
    </RouterView>
    <CorrectionNotification v-if="isLearning" />
  </div>
</template>
