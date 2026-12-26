export const colorNames = [
  'background',
  'surface',
  'content',
  'muted',
  'border',
  'accent',
  'on-accent',
  'error',
  'highlight',
] as const

export type ColorName = (typeof colorNames)[number]

export type ThemeColors = Record<ColorName, string>

export type ThemePreset = { name: string; colors: ThemeColors }

function createPreset(
  name: string,
  background: string,
  surface: string,
  content: string,
  muted: string,
  border: string,
  accent: string,
  onAccent: string,
  error: string,
  highlight: string,
): ThemePreset {
  return {
    name,
    colors: { background, surface, content, muted, border, accent, 'on-accent': onAccent, error, highlight },
  }
}

export const themePresets: ThemePreset[] = [
  createPreset('Paper', '#f6f5f1', '#ffffff', '#22271f', '#676d63', '#d9d8d0', '#2f6b4a', '#ffffff', '#a83226', '#8a5c00'),
  createPreset('Forest', '#171a17', '#20241f', '#e6e8e1', '#a0a79b', '#383e36', '#7cc49b', '#10180f', '#f0988c', '#e8c16a'),
  createPreset('Violet Night', '#0f091a', '#160f24', '#ffffff', '#b5b0bb', '#352b48', '#cbb2ff', '#2a1c50', '#ffbbb2', '#ffb2d6'),
  createPreset('Catppuccin Latte', '#eff1f5', '#ffffff', '#4c4f69', '#5c5f77', '#ccd0da', '#8839ef', '#ffffff', '#d20f39', '#a35a00'),
  createPreset('Catppuccin Frappé', '#303446', '#3b3f52', '#c6d0f5', '#b5bfe2', '#626880', '#ca9ee6', '#232634', '#ea999c', '#e5c890'),
  createPreset('Catppuccin Macchiato', '#24273a', '#363a4f', '#cad3f5', '#b8c0e0', '#5b6078', '#c6a0f6', '#181926', '#ee99a0', '#eed49f'),
  createPreset('Catppuccin Mocha', '#1e1e2e', '#313244', '#cdd6f4', '#bac2de', '#585b70', '#cba6f7', '#11111b', '#f38ba8', '#f9e2af'),
  createPreset('Dracula', '#282a36', '#343746', '#f8f8f2', '#bfc4d9', '#6272a4', '#bd93f9', '#282a36', '#ff8b8b', '#f1fa8c'),
  createPreset('Everforest', '#2d353b', '#343f44', '#d3c6aa', '#b5bdab', '#56635f', '#a7c080', '#232a2e', '#ee9a9c', '#dbbc7f'),
  createPreset('Gruvbox Dark', '#282828', '#32302f', '#ebdbb2', '#bdae93', '#504945', '#fabd2f', '#282828', '#fb7c6b', '#fe8019'),
  createPreset('Gruvbox Light', '#fbf1c7', '#f9f5d7', '#3c3836', '#665c54', '#d5c4a1', '#076678', '#fbf1c7', '#9d0006', '#8f3f00'),
  createPreset('Nord', '#2e3440', '#3b4252', '#eceff4', '#d8dee9', '#4c566a', '#88c0d0', '#2e3440', '#e6a1a8', '#ebcb8b'),
  createPreset('Rosé Pine', '#191724', '#1f1d2e', '#e0def4', '#908caa', '#403d52', '#c4a7e7', '#191724', '#eb6f92', '#f6c177'),
  createPreset('Solarized Dark', '#002b36', '#073642', '#eee8d5', '#93a1a1', '#2f5560', '#4fb0ec', '#002b36', '#ff8a86', '#d9ab1c'),
  createPreset('Solarized Light', '#fdf6e3', '#fffaf0', '#073642', '#586e75', '#ddd6c1', '#1a6aa3', '#ffffff', '#b92623', '#8a6500'),
  createPreset('Tokyo Night', '#1a1b26', '#24283b', '#c0caf5', '#a9b1d6', '#414868', '#7aa2f7', '#1a1b26', '#f7768e', '#e0af68'),
]
