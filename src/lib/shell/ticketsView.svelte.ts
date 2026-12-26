const VIEWS = ["list", "board", "charts"] as const;
export type TicketsView = (typeof VIEWS)[number];

const STORAGE_KEY = "todai:planning-view";

const readView = (): TicketsView => {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    return VIEWS.find((view) => view === stored) ?? "list";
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
