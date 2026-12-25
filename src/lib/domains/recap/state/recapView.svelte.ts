import type { UUID } from "node:crypto";
import type { RecapLayout, TeamTab } from "../model/types";

const TAB_KEY = "todai:team-view-tab";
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

const readTab = (): TeamTab =>
  read(TAB_KEY) === "constellation" ? "constellation" : "recap";

/** What Team View shows, wherever the user goes in the meantime. */
export class RecapView {
  /** The sprint that the user picked, until todai is closed. */
  sprintId = $state<UUID | null>(null);
  /** Who is to be shown to the user, as asked from elsewhere, e.g. from the command palette. */
  personToShow = $state<string>();
  #tab = $state(readTab());
  #layout = $state(readLayout());
  #onlyInProgress = $state(read(FILTER_KEY) === "true");

  /** The same for all the workspaces, kept on this computer: as the layout and the filter. */
  get tab(): TeamTab {
    return this.#tab;
  }

  set tab(tab: TeamTab) {
    this.#tab = tab;
    write(TAB_KEY, tab);
  }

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
