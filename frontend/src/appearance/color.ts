export function readColor(name: string): string {
  const color = getComputedStyle(document.documentElement).getPropertyValue(`--color-${name}`)
  return expandShortHexColor(color.trim())
}

export function expandShortHexColor(color: string): string {
  return /^#[0-9a-f]{3}$/i.test(color) ? color.replace(/[0-9a-f]/gi, '$&$&') : color
}
