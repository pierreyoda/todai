export type TicketsView = "list" | "board";

const STORAGE_KEY = "todai:planning-view";

const readView = (): TicketsView => {
  try {
    return localStorage.getItem(STORAGE_KEY) === "board" ? "board" : "list";
  } catch {
    return "list";
  }
};

/** How the pages of the sprints and chantiers show their tickets: the same for all, kept on this machine. */
class TicketsViewState {
  #current = $state(readView());

  get current(): TicketsView {
    return this.#current;
  }

  set current(view: TicketsView) {
    this.#current = view;
    try {
      localStorage.setItem(STORAGE_KEY, view);
    } catch {
      // Only until todai is restarted, then
    }
  }
}

export const ticketsView = new TicketsViewState();
