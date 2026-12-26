import type { Tag } from "#domains/tags";

/** The tags that a page lets pick in the side panel, to filter what it shows. */
export type PageTags = {
  list: readonly Tag[] | "error" | "loading";
  selectedId: Tag["id"] | null;
  onSelect: (id: Tag["id"] | null) => void;
};

class SidePanelTags {
  #read = $state.raw<() => PageTags | undefined>();

  /** Those of the current page, if it has some. */
  get current(): PageTags | undefined {
    return this.#read?.();
  }

  /** Called while a component of the page is created: they're shown as long as it is, and as `read` gives some. */
  show(read: () => PageTags | undefined) {
    $effect.pre(() => {
      this.#read = read;
      return () => {
        // Unless the next page already shows its own
        if (this.#read === read) this.#read = undefined;
      };
    });
  }
}

export const sidePanelTags = new SidePanelTags();
