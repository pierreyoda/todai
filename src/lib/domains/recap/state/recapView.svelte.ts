import type { UUID } from "node:crypto";
import type { RecapLayout } from "../model/types";

const LAYOUT_KEY = "todai:recap-layout";
const FILTER_KEY = "todai:recap-only-in-progress";

const read = (key: string): string | null => {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
};

const write = (key: string, value: string) => {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Only until todai is restarted, then
  }
};

const readLayout = (): RecapLayout => {
  const layout = read(LAYOUT_KEY);
  return layout === "status" || layout === "grid" ? layout : "chantier";
};

/** What Team Recap shows, wherever the user goes in the meantime. */
export class RecapView {
  /** The sprint that the user picked, until todai is closed. */
  sprintId = $state<UUID | null>(null);
  #layout = $state(readLayout());
  #onlyInProgress = $state(read(FILTER_KEY) === "true");

  /** The same for all the workspaces, kept on this computer: as the filter. */
  get layout(): RecapLayout {
    return this.#layout;
  }

  set layout(layout: RecapLayout) {
    this.#layout = layout;
    write(LAYOUT_KEY, layout);
  }

  get onlyInProgress(): boolean {
    return this.#onlyInProgress;
  }

  set onlyInProgress(isOn: boolean) {
    this.#onlyInProgress = isOn;
    write(FILTER_KEY, String(isOn));
  }
}

export const recapView = new RecapView();
