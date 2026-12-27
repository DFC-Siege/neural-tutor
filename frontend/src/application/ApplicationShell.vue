<script setup lang="ts">
import { computed } from 'vue'
import { accountState } from '../accounts/account'
import CorrectionNotification from '../lesson_review/CorrectionNotification.vue'
import SearchBar from '../search/SearchBar.vue'

const isLoggedIn = computed(() => accountState.value.status === 'logged_in')
const destinations = [
  { name: 'home', label: 'Subjects' },
  { name: 'bookmarks', label: 'Bookmarks' },
  { name: 'settings', label: 'Settings' },
]
</script>

<template>
  <div class="flex h-dvh flex-col">
    <header
      v-if="isLoggedIn"
      class="flex items-center justify-between gap-4 border-b border-border bg-surface px-bar-x"
    >
      <nav class="flex gap-5 overflow-x-auto" aria-label="Main">
        <RouterLink
          v-for="{ name, label } in destinations"
          :key="name"
          :to="{ name }"
          class="border-b-2 border-transparent py-bar-y text-muted hover:text-content"
          exact-active-class="border-accent! text-content!"
        >
          {{ label }}
        </RouterLink>
      </nav>
      <SearchBar />
    </header>
    <RouterView v-slot="{ Component, route }">
      <component :is="Component" :key="route.path" class="min-h-0 flex-1 overflow-y-auto" />
    </RouterView>
    <CorrectionNotification v-if="isLoggedIn" />
  </div>
</template>
