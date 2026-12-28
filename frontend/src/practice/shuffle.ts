export function shuffle<Item>(items: Item[]): Item[] {
  return items
    .map((item) => ({ item, position: Math.random() }))
    .sort((first, second) => first.position - second.position)
    .map(({ item }) => item)
}
