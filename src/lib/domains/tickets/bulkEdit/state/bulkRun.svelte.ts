import type { UUID } from "node:crypto";
import { needsUser } from "#core/integrations";
import type { ChangePlan } from "../model/changes";
import type { OptionChange, OptionOutcome } from "../model/types";

/** Where the change of a ticket stands: not asked yet, being asked, or what became of it. */
export type ChangeState = OptionOutcome | "waiting" | "running";

/** After how many tickets in a row that couldn't be changed the others aren't tried: it would be the same for them. */
const MAX_FAILURES = 2;

/** How often it checks whether Notion can be asked again, or whether it's stopped, in milliseconds. */
const WAIT_STEP = 250;

const isDone = (state: ChangeState): boolean =>
  typeof state === "object" &&
  (state.kind === "updated" || state.kind === "unchanged");

/** Whether it can be tried again: not one that changed in Notion, whose new value the user hasn't seen. */
const canRetry = (state: ChangeState): boolean =>
  !isDone(state) && !(typeof state === "object" && state.kind === "changed");

/** Whether it's likely the same for the next ticket. */
const isFailure = ({ kind }: OptionOutcome): boolean =>
  kind === "problem" || kind === "not_allowed" || kind === "missing";

/** Changes the tickets of a plan in Notion, one at a time. */
export class BulkRun {
  readonly plan: ChangePlan;
  readonly #ask: (change: OptionChange) => Promise<OptionOutcome>;
  #states = $state.raw<ReadonlyMap<UUID, ChangeState>>(new Map());
  /** Those of this run, or of the last one: all of them at first, then those tried again. */
  #asked = $state.raw<readonly UUID[]>([]);
  isRunning = $state(false);
  isStopping = $state(false);
  /** Until when Notion asked to wait, if so. */
  waitingUntil = $state.raw<Date | null>(null);

  constructor(
    plan: ChangePlan,
    ask: (change: OptionChange) => Promise<OptionOutcome>,
  ) {
    this.plan = plan;
    this.#ask = ask;
  }

  stateOf(id: UUID): ChangeState {
    return this.#states.get(id) ?? "waiting";
  }

  #idsWhere(is: (state: ChangeState) => boolean): UUID[] {
    return this.plan.changes
      .map(({ ticket }) => ticket.id)
      .filter((id) => is(this.stateOf(id)));
  }

  /** Those that have the option in Notion now. */
  readonly done = $derived.by(() => this.#idsWhere(isDone));
  readonly toRetry = $derived.by(() => this.#idsWhere(canRetry));
  readonly hasStarted = $derived.by(() => this.#asked.length > 0);

  readonly total = $derived.by(() => this.#asked.length);
  /** How many of `total` were asked. */
  readonly progress = $derived.by(
    () =>
      this.#asked.filter((id) => typeof this.stateOf(id) === "object").length,
  );

  /** Changes them all, or those that couldn't be if it already ran. Resolves once it's over. */
  async start() {
    if (this.isRunning) return;
    this.isRunning = true;
    this.isStopping = false;
    this.#asked = this.toRetry;
    for (const id of this.#asked) this.#set(id, "waiting");
    let failures = 0;
    try {
      for (const { ticket, from } of this.plan.changes) {
        if (!this.#asked.includes(ticket.id)) continue;
        // biome-ignore lint/performance/noAwaitInLoops: one at a time, to stop between two
        const outcome = await this.#change({
          ticketId: ticket.id,
          columnId: this.plan.column.id,
          expected: from?.id ?? null,
          optionId: this.plan.to.id,
        });
        if (!outcome) break;
        this.#set(ticket.id, outcome);
        if (outcome.kind === "problem" && needsUser(outcome.problem)) break;
        failures = isFailure(outcome) ? failures + 1 : 0;
        if (failures >= MAX_FAILURES) break;
      }
    } finally {
      this.isRunning = false;
      this.isStopping = false;
      this.waitingUntil = null;
    }
  }

  /** Lets the ticket being changed end, without starting the next one. */
  stop() {
    this.isStopping = this.isRunning;
  }

  #set(id: UUID, state: ChangeState) {
    this.#states = new Map(this.#states).set(id, state);
  }

  /** Waits as long as Notion asks to. `null` if it's stopped before asking. */
  async #change(change: OptionChange): Promise<OptionOutcome | null> {
    while (!this.isStopping) {
      this.#set(change.ticketId, "running");
      let outcome: OptionOutcome;
      try {
        // biome-ignore lint/performance/noAwaitInLoops: again once Notion can be asked
        outcome = await this.#ask(change);
      } catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        outcome = {
          kind: "problem",
          problem: { kind: "failed", message },
          isUnsure: false,
        };
      }
      if (outcome.kind !== "problem" || outcome.problem.kind !== "rate_limited")
        return outcome;
      this.#set(change.ticketId, "waiting");
      await this.#wait(outcome.problem.resetAt);
    }
    return null;
  }

  async #wait(until: Date) {
    this.waitingUntil = until;
    while (!this.isStopping && Date.now() < until.getTime())
      // biome-ignore lint/performance/noAwaitInLoops: waits step by step
      await new Promise((resolve) => setTimeout(resolve, WAIT_STEP));
    this.waitingUntil = null;
  }
}
