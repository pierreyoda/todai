/** Someone who has tickets in Notion, for the user to pick. */
export type TicketPerson = {
  /** Notion's, as for everyone here. */
  id: string;
  name: string;
  isMe: boolean;
  /** How many tickets they have in the sprint that was asked. */
  tickets: number;
};

/** Someone that the user picked: a column of Team Recap. */
export type RecapPerson = {
  id: string;
  name: string;
  isMe: boolean;
  /** The username of the team member who's the same person, if there's one. */
  githubLogin: string | null;
};

/** A team member who isn't in the recap, though they have tickets in Notion. */
export type MissingMember = {
  login: string;
  personId: string;
  name: string;
};

export type RecapPeople = {
  /** In the order of the columns. */
  people: RecapPerson[];
  missingMembers: MissingMember[];
};
