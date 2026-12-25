<script lang="ts">
import Avatar from "#shared/ui/atoms/Avatar.svelte";
import { hueOf } from "../model/colors";

/** Someone of the team, in their color: the user has the accent, with a ring. */
type PersonAvatarProps = {
  person: { id: string; name: string; isMe: boolean };
  /** For when nothing next to it tells who it is: also its tooltip. */
  label?: string;
  size?: "xs" | "sm" | "md" | "lg";
};
const { person, label, size = "sm" }: PersonAvatarProps = $props();
</script>

<Avatar
  name={person.name}
  {label}
  {size}
  highlighted={person.isMe}
  {...(person.isMe ? { tone: "accent" } : { hue: hueOf(person.id) })}
/>
