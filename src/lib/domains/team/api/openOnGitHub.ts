import { openUrl } from "@tauri-apps/plugin-opener";

/** Opens a page of github.com in the default browser, never in the app. Anything else is ignored (and logged). */
export const openOnGitHub = (url: string) => {
  if (!url.startsWith("https://github.com/")) {
    console.error(`Not opening ${url}: not a page of GitHub`);
    return;
  }
  openUrl(url).catch((error) => console.error(`Could not open ${url}:`, error));
};
