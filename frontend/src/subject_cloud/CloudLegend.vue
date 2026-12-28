<script setup lang="ts">
import { translate } from '../localization/translate'
</script>

<template>
  <ul
    class="pointer-events-none absolute bottom-4 left-4 hidden max-w-[calc(100%-24rem)] flex-wrap gap-x-4 gap-y-1 text-xs text-muted lg:flex"
  >
    <li>{{ translate('Larger: broader') }}</li>
    <li>{{ translate('Brighter: known better') }}</li>
    <li>● {{ translate('Learned') }}</li>
    <li>◐ {{ translate('Started') }}</li>
    <li>○ {{ translate('Not opened') }}</li>
    <li>{{ translate('Ring: several topics') }}</li>
  </ul>
</template>
