<script lang="ts">
import Avatar from "#shared/ui/atoms/Avatar.svelte";
import { avatarOf } from "../model/avatar";

/** Someone of the team, in their color. */
type PersonAvatarProps = {
  person: { id: string; name: string; isMe: boolean };
  /** For when nothing next to it tells who it is: also its tooltip. */
  label?: string;
  size?: "xs" | "sm" | "md" | "lg";
};
const { person, label, size = "sm" }: PersonAvatarProps = $props();
</script>

<Avatar {...avatarOf(person)} {label} {size} />
