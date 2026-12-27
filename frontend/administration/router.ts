import { createRouter, createWebHistory } from 'vue-router'
import SettingsPage from './SettingsPage.vue'
import SharedModelPage from './shared_model/SharedModelPage.vue'
import ToolPage from './tools/ToolPage.vue'
import UserPage from './users/UserPage.vue'

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', name: 'users', component: UserPage },
    { path: '/tools', name: 'tools', component: ToolPage },
    { path: '/language-models', name: 'language_models', component: SharedModelPage },
    { path: '/settings', name: 'settings', component: SettingsPage },
    { path: '/:unknownPath(.*)', redirect: { name: 'users' } },
  ],
})
