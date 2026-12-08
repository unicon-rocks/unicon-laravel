import { defineConfig } from "blume";
import { fathom } from "blume/analytics";

export default defineConfig({
  title: "Unicon",
  description: "Universal icon component for Laravel",
  logo: { image: "/logo.svg", text: "" },
  content: { root: "content" },
  github: {
    owner: "unicon-rocks",
    repo: "unicon-laravel",
    dir: "docs",
  },
  theme: {
    accent: { light: "#E74B8C", dark: "#F081AF" },
    background: { dark: "#111111" },
    mode: "dark",
    toggle: false,
  },
  navigation: {
    tabs: [
      { label: "Laravel PHP", path: "/", icon: "/icons/php.svg" },
      { label: "Laravel Rust", path: "/rust", icon: "/icons/rust.svg" },
    ],
    featured: [
      {
        label: "GitHub",
        href: "https://github.com/unicon-rocks/unicon-laravel",
        icon: "github",
      },
    ],
  },
  seo: {
    og: { image: "/og.png" },
  },
  analytics: [fathom({ site: "PFPWJAUV" })],
  // Fathom only counts event names, so it can't tell good ratings from bad ones.
  feedback: false,
  redirects: [
    // The home page was at /introduction on the previous site.
    { from: "/introduction", to: "/", status: 308 },
    { from: "/rust", to: "/rust/installation", status: 307 },
  ],
  deployment: { site: "https://unicon.rocks" },
});
