import { createRouter, createWebHistory } from 'vue-router'
import { accountState, loadAccount, showLoginPage } from '../accounts/account'
import AccountPage from '../accounts/AccountPage.vue'
import BookmarksPage from '../annotations/bookmarks/BookmarksPage.vue'
import ToolPage from '../custom_tools/ToolPage.vue'
import ToolsPage from '../custom_tools/ToolsPage.vue'
import HomePage from '../overview/HomePage.vue'
import SubjectPage from '../learning/SubjectPage.vue'
import { onUnauthorizedResponse } from '../server/request'
import SettingsPage from '../settings/SettingsPage.vue'
import BuiltInToolPage from '../tools/BuiltInToolPage.vue'
import { toolNames } from '../tools/lesson_tool'

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/account', name: 'account', component: AccountPage },
    { path: '/', name: 'home', component: HomePage },
    { path: '/subjects/:subjectId', name: 'subject', component: SubjectPage, props: true },
    {
      path: '/subjects/:subjectId/chapters/:chapterId',
      name: 'chapter',
      component: SubjectPage,
      props: true,
    },
    { path: '/bookmarks', name: 'bookmarks', component: BookmarksPage },
    { path: '/tools', name: 'tools', component: ToolsPage },
    {
      path: '/tools/built-in/:kind',
      name: 'built_in_tool',
      component: BuiltInToolPage,
      props: true,
      beforeEnter: ({ params }) =>
        Object.hasOwn(toolNames, String(params.kind)) || { name: 'tools' },
    },
    { path: '/tools/:toolId', name: 'tool', component: ToolPage, props: true },
    { path: '/settings', name: 'settings', component: SettingsPage },
    { path: '/:unknownPath(.*)', redirect: { name: 'home' } },
  ],
})

router.beforeEach(async (destination) => {
  if (accountState.value.status === 'unknown') {
    await loadAccount()
  }
  const isLoggedIn = accountState.value.status === 'logged_in'
  if (!isLoggedIn && destination.name !== 'account') {
    return { name: 'account' }
  }
  if (isLoggedIn && destination.name === 'account') {
    return { name: 'home' }
  }
  return true
})

onUnauthorizedResponse(() => {
  if (accountState.value.status === 'logged_in') {
    showLoginPage()
  }
})
