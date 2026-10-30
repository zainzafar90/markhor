import { deriveTheme, type ThemeSeed } from "./theme-derive.ts";
import type { Theme } from "./theme-roles.ts";

/* palettes from deesign's theme crate; see NOTICE.md */
const SEEDS: readonly ThemeSeed[] = [
  {
    name: "markhor",
    label: "Markhor",
    scheme: "dark",
    ground: ["#0b0b0c", "#0e0e10", "#141416"],
    ink: ["#f5f5f0", "#ababaf", "#8b8b90"],
    accent: "#5ce0c0",
    button: { fill: "#5ce0c0", text: "#0b0b0c" },
    tones: ["#7aa8f0", "#f0c060", "#f28b82", "#93d36b"],
    syntax: ["#5ce0c0", "#a8d98a", "#f0b27a", "#7f8a86", "#7aa8f0", "#c3a6f0", "#e8c880"],
  },
  {
    name: "zeron-dark",
    label: "Zeron Dark",
    scheme: "dark",
    ground: ["#060606", "#0d0d0d", "#0e0e0e"],
    ink: ["#e8e8ea", "#a9a9ae", "#85858a"],
    accent: "#8b7cf6",
    tones: ["#60a5fa", "#facc15", "#f87171", "#34d399"],
    syntax: ["#8b7cf6", "#34d399", "#facc15", "#92929a", "#60a5fa", "#c084fc", "#22d3ee"],
  },
  {
    name: "dusk",
    label: "Dusk",
    scheme: "dark",
    ground: ["#171923", "#12131a", "#1c1e29"],
    ink: ["#e6e7ef", "#a7aabd", "#8e92a6"],
    accent: "#a596f7",
    button: { fill: "#e6e7ef", text: "#12131a" },
    tones: ["#8fb2ff", "#f0c06a", "#f68f86", "#74d0a0"],
    syntax: ["#a596f7", "#8fd9ae", "#f2a96f", "#8e92a6", "#8fb2ff", "#f0c06a", "#d7a3ec"],
  },
  {
    name: "zeron-light",
    label: "Zeron Light",
    scheme: "light",
    ground: ["#ffffff", "#f3f3f5", "#ffffff"],
    ink: ["#303035", "#62626a", "#797981"],
    accent: "#5b43e8",
    tones: ["#2563eb", "#a16207", "#dc2626", "#15803d"],
    syntax: ["#5b43e8", "#15803d", "#a16207", "#6b7280", "#2563eb", "#7e22ce", "#0e7490"],
  },
  {
    name: "catppuccin-mocha",
    label: "Catppuccin Mocha",
    scheme: "dark",
    ground: ["#1e1e2e", "#181825", "#242436"],
    ink: ["#cdd6f4", "#a6adc8", "#9399b2"],
    accent: "#cba6f7",
    tones: ["#89b4fa", "#f9e2af", "#f38ba8", "#a6e3a1"],
    syntax: ["#cba6f7", "#a6e3a1", "#fab387", "#6c7086", "#89b4fa", "#f9e2af", "#f5c2e7"],
  },
  {
    name: "catppuccin-latte",
    label: "Catppuccin Latte",
    scheme: "light",
    ground: ["#eff1f5", "#e6e9ef", "#f7f8fa"],
    ink: ["#4c4f69", "#5c5f77", "#6c6f85"],
    accent: "#8839ef",
    tones: ["#1e66f5", "#df8e1d", "#d20f39", "#40a02b"],
    syntax: ["#8839ef", "#40a02b", "#fe640b", "#8c8fa1", "#1e66f5", "#df8e1d", "#ea76cb"],
  },
  {
    name: "tokyo-night",
    label: "Tokyo Night",
    scheme: "dark",
    ground: ["#1a1b26", "#16161e", "#1f2335"],
    ink: ["#c0caf5", "#9aa5ce", "#7f87ad"],
    accent: "#7aa2f7",
    tones: ["#7aa2f7", "#e0af68", "#f7768e", "#9ece6a"],
    syntax: ["#bb9af7", "#9ece6a", "#ff9e64", "#565f89", "#7aa2f7", "#2ac3de", "#e0af68"],
  },
  {
    name: "tokyo-night-light",
    label: "Tokyo Night Light",
    scheme: "light",
    ground: ["#d5d6db", "#cbccd1", "#e1e2e7"],
    ink: ["#343b59", "#485e7d", "#5a6378"],
    accent: "#34548a",
    tones: ["#34548a", "#8f5e15", "#8c4351", "#33635c"],
    syntax: ["#5a4a78", "#33635c", "#965027", "#6c6e75", "#34548a", "#0f4b6e", "#8f5e15"],
  },
  {
    name: "dracula",
    label: "Dracula",
    scheme: "dark",
    ground: ["#282a36", "#21222c", "#2d303e"],
    ink: ["#f8f8f2", "#c5c8c6", "#9a9cab"],
    accent: "#bd93f9",
    tones: ["#bd93f9", "#f1fa8c", "#ff5555", "#50fa7b"],
    syntax: ["#ff79c6", "#f1fa8c", "#bd93f9", "#6272a4", "#50fa7b", "#8be9fd", "#50fa7b"],
  },
  {
    name: "github-dark",
    label: "GitHub Dark",
    scheme: "dark",
    ground: ["#0d1117", "#010409", "#161b22"],
    ink: ["#e6edf3", "#8b949e", "#6e7681"],
    accent: "#2f81f7",
    tones: ["#58a6ff", "#d29922", "#f85149", "#3fb950"],
    syntax: ["#ff7b72", "#a5d6ff", "#79c0ff", "#8b949e", "#d2a8ff", "#ffa657", "#ffa657"],
  },
  {
    name: "github-light",
    label: "GitHub Light",
    scheme: "light",
    ground: ["#ffffff", "#f6f8fa", "#ffffff"],
    ink: ["#1f2328", "#656d76", "#818b98"],
    accent: "#0969da",
    tones: ["#0969da", "#9a6700", "#cf222e", "#1a7f37"],
    syntax: ["#cf222e", "#0a3069", "#0550ae", "#6e7781", "#8250df", "#953800", "#953800"],
  },
  {
    name: "ayu-dark",
    label: "Ayu Dark",
    scheme: "dark",
    ground: ["#10141c", "#0d1017", "#141821"],
    ink: ["#bfbdb6", "#8a9199", "#5a6673"],
    accent: "#e6b450",
    tones: ["#4fbfff", "#ffb454", "#d95757", "#70bf56"],
    syntax: ["#ff8f40", "#aad94c", "#d2a6ff", "#5a6673", "#ffb454", "#39bae6", "#e6c08a"],
  },
  {
    name: "ayu-mirage",
    label: "Ayu Mirage",
    scheme: "dark",
    ground: ["#242936", "#1f2430", "#282e3b"],
    ink: ["#cccac2", "#8a94a6", "#6e7c8f"],
    accent: "#ffcc66",
    tones: ["#6acdff", "#ffcc66", "#ff6666", "#87d96c"],
    syntax: ["#ffa659", "#d5ff80", "#dfbfff", "#6e7c8f", "#ffcd66", "#5ccfe6", "#d9be98"],
  },
  {
    name: "ayu-light",
    label: "Ayu Light",
    scheme: "light",
    ground: ["#fcfcfc", "#f8f9fa", "#fafafa"],
    ink: ["#5c6166", "#828e9f", "#969da8"],
    accent: "#f29718",
    tones: ["#21a1e2", "#eba400", "#e65050", "#6cbf43"],
    syntax: ["#fa8532", "#86b300", "#a37acc", "#adaeb1", "#f29718", "#55b4d4", "#e59645"],
  },
];

let core: readonly Theme[] | null = null;
let all: readonly Theme[] | null = null;
let loading: Promise<void> | null = null;

/* derived on first use, off the boot path */
export function namedThemes(): readonly Theme[] {
  core ??= SEEDS.map(deriveTheme);
  return all ?? core;
}

/* extra palettes are a separate chunk; load before listing */
export function loadMoreThemes(): Promise<void> {
  loading ??= import("./theme-seeds-more.ts").then(({ MORE_SEEDS }) => {
    core ??= SEEDS.map(deriveTheme);
    all = [...core, ...MORE_SEEDS.map(deriveTheme)];
  });
  loading.catch(() => (loading = null));

  return loading;
}

const FEATURED = ["markhor", "dusk"];

export function featuredThemes(): readonly Theme[] {
  return namedThemes().filter((theme) => FEATURED.includes(theme.name));
}
