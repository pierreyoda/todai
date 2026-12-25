<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";

type TicketBadgeProps = {
  /** Its urgent flag, or that it's started (in the board's "Doing" column). */
  kind: "urgent" | "doing";
  /** E.g. when it was started. */
  title?: string;
};
const { kind, title }: TicketBadgeProps = $props();

const BADGES = {
  urgent: { word: "Urgent", tone: "danger" },
  doing: { word: "Doing", tone: "info" },
} as const;
const { word, tone } = $derived(BADGES[kind]);
</script>

<Badge {tone} dot {title}>{word}</Badge>
