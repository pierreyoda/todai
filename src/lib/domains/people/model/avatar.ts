import type { Hue, Tone } from "#shared/ui/props.ts";
import type { TeamPerson } from "./types";

/** How someone looks, wherever they're shown: in their color if they're in the team, or in the accent for the user, with a ring. */
export const avatarOf = ({
  name,
  isMe,
  hue,
}: Pick<TeamPerson, "name" | "isMe" | "hue">): {
  name: string;
  hue?: Hue;
  tone?: Tone;
  highlighted: boolean;
} => ({
  name,
  highlighted: isMe,
  ...(!isMe && hue ? { hue } : { tone: isMe ? "accent" : "neutral" }),
});
