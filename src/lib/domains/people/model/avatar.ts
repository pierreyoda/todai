import type { Hue, Tone } from "#shared/ui/props.ts";
import { hueOf } from "./colors";
import type { TeamPerson } from "./types";

/** How someone looks, wherever they're shown: in their color, or in the accent for the user, with a ring. */
export const avatarOf = ({
  id,
  name,
  isMe,
}: Pick<TeamPerson, "id" | "name" | "isMe">): {
  name: string;
  hue?: Hue;
  tone?: Tone;
  highlighted: boolean;
} => ({
  name,
  highlighted: isMe,
  ...(isMe ? { tone: "accent" } : { hue: hueOf(id) }),
});
