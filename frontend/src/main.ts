import { createApp } from 'vue'
import { appearance, applyAppearance } from './appearance/appearance'
import ApplicationShell from './application/ApplicationShell.vue'
import { router } from './application/router'
import './application/styles.css'

applyAppearance(appearance.value)
createApp(ApplicationShell).use(router).mount('#application')
