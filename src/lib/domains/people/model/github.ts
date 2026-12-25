import type { MemberSuggestion, TeamPerson } from "./types";

/** What to tell of the GitHub account of someone. */
export type GitHubLink =
  /** The user: todai knows who they are. */
  | { kind: "me"; login: string }
  | { kind: "linked"; login: string }
  /** Certainly theirs, for the user to confirm. */
  | { kind: "suggested"; login: string }
  | { kind: "none" };

/** `myLogin` is who the user is in the team. */
export const linkOf = (
  { id, isMe, githubLogin }: Pick<TeamPerson, "id" | "isMe" | "githubLogin">,
  suggestions: readonly MemberSuggestion[],
  myLogin: string,
): GitHubLink => {
  if (githubLogin !== null)
    return isMe && githubLogin === myLogin
      ? { kind: "me", login: githubLogin }
      : { kind: "linked", login: githubLogin };
  const suggestion = suggestions.find(({ personId }) => personId === id);
  return suggestion
    ? { kind: "suggested", login: suggestion.login }
    : { kind: "none" };
};

/** The members that `person` can be: theirs, and those that nobody else is. Not the user, if they're there too. */
export const loginsFor = (
  person: Pick<TeamPerson, "githubLogin">,
  people: readonly Pick<TeamPerson, "isMe" | "githubLogin">[],
  logins: readonly string[],
  myLogin: string,
): string[] => {
  const taken = new Set(people.map(({ githubLogin }) => githubLogin));
  if (people.some(({ isMe }) => isMe)) taken.add(myLogin);
  return logins.filter(
    (login) => login === person.githubLogin || !taken.has(login),
  );
};
