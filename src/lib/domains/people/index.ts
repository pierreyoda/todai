/** What the rest of the frontend may use of domains/people. */
export {
  createChangePeopleMutation,
  type PeopleChange,
} from "./api/mutations";
export {
  teamPeopleQueryOptions,
  ticketPeopleQueryOptions,
} from "./api/queries";
export { createFindHolders } from "./model/holders";
export { shortNames } from "./model/names";
export {
  findPeople,
  isSelectionToPush,
  personAfterDrop,
} from "./model/selection";
export type { Held, TeamPerson, TicketPerson } from "./model/types";
export { default as PersonAvatar } from "./ui/PersonAvatar.svelte";
