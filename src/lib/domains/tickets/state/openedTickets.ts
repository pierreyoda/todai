import { untrack } from "svelte";
import type { Ticket } from "../model/types";

type Listener = (id: Ticket["id"]) => void;

const listeners = new Set<Listener>();

/** Calls `listener` each time that the window of a ticket opens, from anywhere. Returns how to stop. */
export const onTicketOpened = (listener: Listener): (() => void) => {
  listeners.add(listener);
  return () => listeners.delete(listener);
};

/** Also from an effect: it doesn't depend on what the listeners read. */
export const tellTicketOpened: Listener = (id) =>
  untrack(() => {
    for (const listener of listeners) listener(id);
  });
