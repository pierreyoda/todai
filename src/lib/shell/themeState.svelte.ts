import { getCurrentWindow } from "@tauri-apps/api/window";

/** Also read by the script of `app.html`, before the first image. */
const STORAGE_KEY = "todai:theme";
/** While it changes: `base.css` then stops all the transitions. */
const CHANGE_ATTRIBUTE = "data-theme-change";

export const THEME_CHOICES = ["system", "light", "dark"] as const;
export type ThemeChoice = (typeof THEME_CHOICES)[number];
export type Theme = Exclude<ThemeChoice, "system">;

const isThemeChoice = (value: unknown): value is ThemeChoice =>
  THEME_CHOICES.some((choice) => choice === value);

const readChoice = (): ThemeChoice => {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    return isThemeChoice(stored) ? stored : "system";
  } catch {
    return "system";
  }
};

/** Shows the page in `theme`, at once: the colors of its elements don't fade to those of the other theme. */
const show = (theme: Theme) => {
  const root = document.documentElement;
  if (root.dataset.theme === theme) return;
  root.toggleAttribute(CHANGE_ATTRIBUTE, true);
  root.dataset.theme = theme;
  requestAnimationFrame(() =>
    requestAnimationFrame(() => root.toggleAttribute(CHANGE_ATTRIBUTE, false)),
  );
};

/** For the title bar, and for what the system draws. */
const showInWindow = (choice: ThemeChoice) => {
  // There is none for the preview page in a browser
  if (!("__TAURI_INTERNALS__" in window)) return;
  getCurrentWindow()
    .setTheme(choice === "system" ? null : choice)
    .catch((error) =>
      console.error("Could not change the theme of the window:", error),
    );
};

/** The theme that the user chose. It's kept on this machine, across restarts and workspaces. */
class ThemeState {
  #choice = $state(readChoice());

  get choice(): ThemeChoice {
    return this.#choice;
  }

  choose(choice: ThemeChoice) {
    this.#choice = choice;
    try {
      localStorage.setItem(STORAGE_KEY, choice);
    } catch {
      // Only until todai is restarted, then
    }
    this.#apply();
  }

  /** Applies the choice, then follows the theme of the system as long as it's the choice. Returns how to stop. */
  start(): () => void {
    const system = matchMedia("(prefers-color-scheme: light)");
    const follow = () => {
      if (this.#choice === "system") show(system.matches ? "light" : "dark");
    };
    system.addEventListener("change", follow);
    this.#apply();
    return () => system.removeEventListener("change", follow);
  }

  #apply() {
    const isLight =
      this.#choice === "system"
        ? matchMedia("(prefers-color-scheme: light)").matches
        : this.#choice === "light";
    show(isLight ? "light" : "dark");
    // The window then tells the theme of the system again: `start` follows it
    showInWindow(this.#choice);
  }
}

export const theme = new ThemeState();
