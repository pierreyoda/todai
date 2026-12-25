/** What the rest of the frontend may use of domains/people. */
export { teamPeopleQueryOptions } from "./api/queries";
export { createFindHolders } from "./model/holders";
export { shortNames } from "./model/names";
export type { Held, TeamPerson } from "./model/types";
export { default as PeopleSettings } from "./ui/PeopleSettings.svelte";
export { default as PersonAvatar } from "./ui/PersonAvatar.svelte";
