import type { Category, KnowledgeOverview } from '../../knowledge_graph/knowledge_overview'

const mostGroupsAfterSplitting = 11
const smallestSplitGroup = 8
const largestShareOfGroup = 0.25

type CategoryBranch = { category: Category; branches: CategoryBranch[]; subjectCount: number }

export function chooseGroupCategories(overview: KnowledgeOverview): ReadonlySet<string> {
  let groups = growBranches(overview, null).map(skipSingleParents)
  for (;;) {
    const largest = groups.reduce<CategoryBranch | undefined>(
      (largest, group) =>
        largest === undefined || group.subjectCount > largest.subjectCount ? group : largest,
      undefined,
    )
    if (
      largest === undefined ||
      !holdsSeveralFields(largest) ||
      largest.subjectCount < smallestSplitGroup ||
      largest.subjectCount < overview.subjects.length * largestShareOfGroup ||
      groups.length + largest.branches.length > mostGroupsAfterSplitting
    ) {
      break
    }
    groups = groups.filter((group) => group !== largest)
    groups.push(...largest.branches.map(skipSingleParents))
  }
  return new Set(groups.map(({ category }) => category.id))
}

function holdsSeveralFields({ branches }: CategoryBranch): boolean {
  return branches.filter((branch) => branch.branches.length > 0).length > 1
}

function growBranches(overview: KnowledgeOverview, parentId: string | null): CategoryBranch[] {
  return overview.categories
    .filter(({ parent_category_id }) => parent_category_id === parentId)
    .map((category) => {
      const branches = growBranches(overview, category.id)
      const ownCount = overview.subjects.filter(({ category_ids }) =>
        category_ids.includes(category.id),
      ).length
      const subjectCount = branches.reduce((sum, branch) => sum + branch.subjectCount, ownCount)
      return { category, branches, subjectCount }
    })
    .filter(({ subjectCount }) => subjectCount > 0)
}

function skipSingleParents(branch: CategoryBranch): CategoryBranch {
  const [onlyBranch, ...otherBranches] = branch.branches
  return onlyBranch !== undefined &&
    otherBranches.length === 0 &&
    onlyBranch.subjectCount === branch.subjectCount
    ? skipSingleParents(onlyBranch)
    : branch
}
