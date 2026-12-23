import type { UUID } from "node:crypto";

/** What Team Recap shows, wherever the user goes in the meantime. */
class RecapView {
  /** The sprint that the user picked, until todai is closed. */
  sprintId = $state<UUID | null>(null);
}

export const recapView = new RecapView();
