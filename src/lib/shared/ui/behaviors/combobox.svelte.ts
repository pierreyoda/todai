import { matchingOptions, newValue, type Option, stepOption } from "./options";

/** An option of the list: `isNew` is what's typed, to add as it is. */
export type ComboboxItem = Option & { isNew?: boolean };

type ComboboxSource = {
  /** For the ids of its list and its items. */
  id: string;
  options: () => readonly Option[];
  /** What they're searched by. */
  typed: () => string;
  /** Whether what's typed can be a value itself. */
  creatable: () => boolean;
  /** Whether `options` already are the results of the search. */
  searched: () => boolean;
  /** The value highlighted at first. */
  current?: () => string | null;
  /** One is always highlighted: the first one, until the user goes to another one. */
  alwaysActive?: boolean;
  onPick: (item: ComboboxItem) => void;
};

/** The list under a text input, which keeps the focus: its highlighted item, and its keys. */
export class Combobox {
  readonly #source: ComboboxSource;

  open = $state(false);
  #active = $state(-1);
  /** The value of the one that the user went to: it stays highlighted when it moves in the list. */
  #reached = $state<string | null>(null);

  readonly items = $derived.by((): ComboboxItem[] => {
    const { options, typed, creatable, searched } = this.#source;
    const found = searched()
      ? [...options()]
      : matchingOptions(options(), typed());
    const added = creatable() ? newValue(options(), typed()) : null;
    return added === null
      ? found
      : [...found, { value: added, label: added, isNew: true }];
  });
  /** The index of the highlighted one, or -1. */
  readonly active = $derived.by(() => {
    if (this.#source.alwaysActive) {
      const reached = this.items.findIndex(
        ({ value }) => value === this.#reached,
      );
      return reached === -1 ? stepOption(this.items, -1, 1) : reached;
    }
    return this.#active < this.items.length ? this.#active : -1;
  });
  /** Whether the user went to the highlighted one, rather than only typed. */
  readonly isReached = $derived(
    this.active !== -1 && this.items[this.active]?.value === this.#reached,
  );

  constructor(source: ComboboxSource) {
    this.#source = source;
  }

  get listId(): string {
    return `${this.#source.id}-list`;
  }
  itemId(index: number): string {
    return `${this.#source.id}-item-${index}`;
  }

  /** The attributes of the input. */
  get input() {
    const isExpanded = this.open && this.items.length > 0;
    return {
      role: "combobox",
      autocomplete: "off",
      spellcheck: false,
      "aria-autocomplete": "list",
      "aria-haspopup": "listbox",
      "aria-expanded": isExpanded,
      "aria-controls": isExpanded ? this.listId : undefined,
      "aria-activedescendant":
        isExpanded && this.active !== -1 ? this.itemId(this.active) : undefined,
    } as const;
  }

  show() {
    if (this.open) return;
    this.open = true;
    const current = this.#source.current?.() ?? null;
    this.#active = this.items.findIndex(
      ({ value, disabled }) => value === current && !disabled,
    );
  }

  /** To call when what's typed changes: Enter then picks the best result. */
  search() {
    this.open = true;
    this.#reached = null;
    this.#active = this.#source.typed().trim()
      ? stepOption(this.items, -1, 1)
      : -1;
  }

  hide() {
    this.open = false;
    this.#active = -1;
    this.#reached = null;
  }

  highlight(index: number) {
    if (this.items[index]?.disabled) return;
    this.#active = index;
    this.#reached = this.items[index]?.value ?? null;
  }

  pick(item: ComboboxItem | undefined) {
    if (item && !item.disabled) this.#source.onPick(item);
  }

  /** Returns whether the key was for the list. */
  handleKeydown(event: KeyboardEvent): boolean {
    if (event.isComposing || event.metaKey || event.ctrlKey) return false;
    switch (event.key) {
      case "ArrowDown":
      case "ArrowUp": {
        const step = event.key === "ArrowDown" ? 1 : -1;
        const wasOpen = this.open;
        this.show();
        if (wasOpen || this.active === -1)
          this.highlight(stepOption(this.items, this.active, step));
        break;
      }
      case "Enter":
        // Nor does it send the form: what's typed isn't a value yet
        if (!this.open || (this.active === -1 && !this.#source.typed().trim()))
          return false;
        this.pick(this.items[this.active]);
        break;
      case "Escape":
        if (!this.open) return false;
        this.hide();
        // Not for the modal that it's in
        event.stopPropagation();
        break;
      default:
        return false;
    }
    event.preventDefault();
    return true;
  }
}
