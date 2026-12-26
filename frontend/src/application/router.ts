import { createRouter, createWebHistory } from 'vue-router'
import { accountState, loadAccount } from '../accounts/account'
import AccountPage from '../accounts/AccountPage.vue'
import LanguageModelPage from '../language_models/LanguageModelPage.vue'
import { onUnauthorizedResponse } from '../server/request'
import KnowledgeGraphPage from '../learning/KnowledgeGraphPage.vue'

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/account', name: 'account', component: AccountPage },
    { path: '/language-model', name: 'language_model', component: LanguageModelPage },
    {
      path: '/:subjectId?',
      name: 'knowledge_graph',
      component: KnowledgeGraphPage,
      props: true,
    },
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
    return { name: 'knowledge_graph' }
  }
  return true
})

onUnauthorizedResponse(() => {
  if (accountState.value.status === 'logged_in') {
    accountState.value = { status: 'logged_out' }
    router.push({ name: 'account' })
  }
})
