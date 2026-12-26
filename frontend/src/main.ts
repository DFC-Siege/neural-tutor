import { createApp } from 'vue'
import ApplicationShell from './application/ApplicationShell.vue'
import { router } from './application/router'
import './application/styles.css'

createApp(ApplicationShell).use(router).mount('#application')
