import { tmpdir } from "node:os";
import { join } from "node:path";
import { mergeConfig } from "vite";
import config from "../../vite.config.js";

/** The application for the tests: beside the one in development, and without reloading while they run. */
export default mergeConfig(config({ command: "serve", mode: "development" }), {
  cacheDir: join(tmpdir(), `todai-a11y-${process.env.A11Y_PORT}`),
  server: { hmr: false, watch: null },
});
