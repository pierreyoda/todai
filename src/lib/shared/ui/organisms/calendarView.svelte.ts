import type { CalendarMove, CalendarSource } from "./calendar";

/**
 * What a `Calendar` shows, for a component that picks days: the day that the keys are on, which sets the month. Give it
 * the `attributes`.
 */
export class CalendarView {
  readonly #getSource: () => CalendarSource;
  /** The day where Tab enters. */
  focused = $state("");
  #today = $state("");
  readonly #month = $derived.by(() => this.#getSource().monthOf(this.focused));

  readonly attributes = $derived.by(() => ({
    weekdays: this.#getSource().weekdays,
    title: this.#month?.title ?? "",
    weeks: this.#month?.weeks ?? [],
    focused: this.focused,
    today: this.#today,
    onMove: this.move,
    onPrevious: this.#find({ months: -1 })
      ? () => this.move({ months: -1 })
      : undefined,
    onNext: this.#find({ months: 1 })
      ? () => this.move({ months: 1 })
      : undefined,
  }));

  /** `day` is where it starts: today by default. */
  constructor(getSource: () => CalendarSource, day?: string | null) {
    this.#getSource = getSource;
    this.show(day);
  }

  get today(): string {
    return this.#today;
  }

  /** Goes to a day, each time it's opened: today by default, which may have changed since the last time. */
  show(day?: string | null): void {
    this.#today = this.#getSource().today();
    this.focused = day ?? this.#today;
  }

  readonly move = (by: CalendarMove): void => {
    this.focused = this.#find(by) ?? this.focused;
  };

  /** Null if there is no such day, or if its month can't be shown. */
  #find(by: CalendarMove): string | null {
    const source = this.#getSource();
    const day = source.move(this.focused, by);
    return day && source.monthOf(day) ? day : null;
  }
}
