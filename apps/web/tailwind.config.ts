import type { Config } from "tailwindcss";

const config: Config = {
  content: ["./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        terminal: {
          bg: "#0b0f14",
          panel: "#121821",
          border: "#1e2a38",
          muted: "#8b9bb0",
          text: "#e7eef7",
          accent: "#3d9cf0",
          up: "#3ecf8e",
          down: "#f07178",
          warn: "#e6b450",
        },
      },
      fontFamily: {
        display: ["var(--font-plex-sans)", "Segoe UI", "sans-serif"],
        mono: ["var(--font-plex-mono)", "Consolas", "monospace"],
      },
      boxShadow: {
        panel: "0 0 0 1px #1e2a38",
      },
    },
  },
  plugins: [],
};

export default config;
