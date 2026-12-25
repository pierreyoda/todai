<script lang="ts">
import Avatar from "#shared/ui/atoms/Avatar.svelte";
import type { Hue } from "#shared/ui/props.ts";
import { avatarOf } from "../model/avatar";

/** Someone of the team, in their color, or someone else, in gray. */
type PersonAvatarProps = {
  person: { name: string; isMe: boolean; hue?: Hue };
  /** For when nothing next to it tells who it is: also its tooltip. */
  label?: string;
  size?: "xs" | "sm" | "md" | "lg";
};
const { person, label, size = "sm" }: PersonAvatarProps = $props();
</script>

<Avatar {...avatarOf(person)} {label} {size} />
