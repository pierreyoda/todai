import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";

/** Beside the output of the application: a test run must not replace it. */
const OUT = ".svelte-kit/a11y";

export default defineConfig({
  plugins: [
    tailwindcss(),
    sveltekit({
      preprocess: vitePreprocess(),
      adapter: adapter({ fallback: "index.html", pages: `${OUT}/site` }),
      outDir: OUT,
    }),
  ],
  build: { minify: false },
});
