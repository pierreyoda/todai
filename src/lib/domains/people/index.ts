/** What the rest of the frontend may use of domains/people. */
export {
  peopleTicketsQueryOptions,
  teamPeopleQueryOptions,
} from "./api/queries";
export { avatarOf } from "./model/avatar";
export { drawnOf } from "./model/constellation";
export { createFindHolders } from "./model/holders";
export { shortNames } from "./model/names";
export type { Held, PeopleTickets, TeamPerson } from "./model/types";
export {
  createPeopleFilter,
  type HeldTickets,
  type PeopleFilter,
} from "./state/peopleFilter.svelte";
export { createPersonOf } from "./state/personOf.svelte";
export { default as PeopleRow } from "./ui/PeopleRow.svelte";
export { default as PeopleSettings } from "./ui/PeopleSettings.svelte";
export { default as PersonAvatar } from "./ui/PersonAvatar.svelte";
export { default as PressedPeopleChip } from "./ui/PressedPeopleChip.svelte";
export { default as PressedPeopleTotal } from "./ui/PressedPeopleTotal.svelte";
export { default as TeamConstellation } from "./ui/TeamConstellation.svelte";
