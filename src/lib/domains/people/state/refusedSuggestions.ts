import { Dismissals } from "#shared/utils/dismissals.svelte.ts";
import type { MemberSuggestion } from "../model/types";

/** Who isn't a team member, though a suggestion told so: on this computer only, for `recap.json` can't tell it. */
const refused = new Dismissals("todai:refused-github-suggestions");
const keyOf = ({ personId, login }: MemberSuggestion) => `${personId} ${login}`;

export const refusedSuggestions = {
  has: (suggestion: MemberSuggestion) => refused.has(keyOf(suggestion)),
  add: (suggestion: MemberSuggestion) => refused.add(keyOf(suggestion)),
};
