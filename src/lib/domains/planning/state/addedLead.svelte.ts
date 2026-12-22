import {
  ADDED,
  type ChantierSection,
  leadOptions,
  ledBy,
} from "../model/chantiers";

const STORAGE_KEY = "todai:added-chantiers-lead";

const readLead = (): string | null => {
  try {
    return localStorage.getItem(STORAGE_KEY);
  } catch {
    return null;
  }
};

/** Kept on this machine: not used where this person leads nothing, e.g. in another workspace. */
let picked = $state(readLead());

const pickLead = (leadId: string | null) => {
  picked = leadId;
  try {
    if (leadId === null) localStorage.removeItem(STORAGE_KEY);
    else localStorage.setItem(STORAGE_KEY, leadId);
  } catch {
    // Only until todai is restarted, then
  }
};

/** Whose chantiers are shown among the ones that the synced sprints added, which are the whole team's. */
export const createAddedLead = (
  getSections: () => readonly ChantierSection[],
  getUserId: () => string | undefined,
) => {
  const added = $derived(getSections().find(({ key }) => key === ADDED));
  const options = $derived(leadOptions(added?.items ?? [], getUserId()));
  const current = $derived(
    options.find(({ leadId }) => leadId === picked) ?? options.at(0),
  );
  return {
    /** Empty if there's nothing to pick from. */
    get options() {
      return options;
    },
    get current() {
      return current;
    },
    pick: pickLead,
    /** The sections, with only those to show. */
    get sections() {
      const leadId = current?.leadId ?? null;
      return getSections().map((section) =>
        section === added && leadId !== null
          ? {
              ...section,
              items: ledBy(section.items, leadId),
              total: section.items.length,
            }
          : section,
      );
    },
  };
};

export type AddedLead = ReturnType<typeof createAddedLead>;
