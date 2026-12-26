import { ref } from 'vue'

const storageKey = 'collapsed_categories'

export const collapsedCategoryIds = ref<ReadonlySet<string>>(loadCollapsedCategoryIds())

function loadCollapsedCategoryIds(): ReadonlySet<string> {
  try {
    return new Set<string>(JSON.parse(localStorage.getItem(storageKey) ?? '[]'))
  } catch {
    return new Set()
  }
}

export function setCollapsedCategories(categoryIds: Iterable<string>) {
  collapsedCategoryIds.value = new Set(categoryIds)
  localStorage.setItem(storageKey, JSON.stringify([...collapsedCategoryIds.value]))
}

export function toggleCategory(categoryId: string) {
  const isCollapsed = collapsedCategoryIds.value.has(categoryId)
  setCollapsedCategories(
    isCollapsed
      ? [...collapsedCategoryIds.value].filter((id) => id !== categoryId)
      : [...collapsedCategoryIds.value, categoryId],
  )
}
