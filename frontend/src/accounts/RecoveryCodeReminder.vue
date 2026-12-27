<script setup lang="ts">
import { translate } from '../localization/translate'
</script>

<template>
  <p class="border-b border-highlight bg-surface px-bar-x py-2 text-sm" role="status">
    {{ translate('You have not saved a recovery code yet.') }}
    <RouterLink class="text-link" :to="{ name: 'settings' }">
      {{ translate('Make a new recovery code') }}
    </RouterLink>
  </p>
</template>
