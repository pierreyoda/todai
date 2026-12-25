<script lang="ts">
import Avatar from "#shared/ui/atoms/Avatar.svelte";

type MemberAvatarProps = {
  /** How they're called. */
  name: string;
  /** For when nothing next to it tells who it is, e.g. "Assigned to Mona": also its tooltip. */
  label?: string;
  size?: "sm" | "md";
  /** Whether it's the user: with a ring of the main color. */
  isMe?: boolean;
};
const { name, label, size = "sm", isMe = false }: MemberAvatarProps = $props();
</script>

<Avatar {name} {label} {size} highlighted={isMe} />
