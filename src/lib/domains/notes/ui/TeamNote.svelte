<script lang="ts">
import { MarkdownContent } from "#core/markdown";
import { createTeamMembers, MemberAvatar } from "#domains/team";
import Text from "#shared/ui/atoms/Text.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { formatDateTime } from "#shared/utils/timestamps.ts";
import type { TeamNote } from "../model/types";

/** The note that a teammate wrote and shares, with who they are: read only, tasks included. */
type TeamNoteProps = {
  note: TeamNote;
  /** `sm` is for a preview, e.g. in a popover. */
  size?: "sm" | "md";
};
const { note, size }: TeamNoteProps = $props();

const members = createTeamMembers();
const author = $derived(members.nameOf(note.author));
</script>

<article class="flex min-w-0 flex-col gap-2" aria-label={`Note of ${author}`}>
  <Inline as="header">
    <MemberAvatar name={author} />
    <Text as="span" level="strong" weight="medium" truncate>{author}</Text>
    <Text
      as="time"
      size="caption"
      level="muted"
      datetime={note.updatedAt.toISOString()}
      class="ml-auto shrink-0"
    >
      Edited {formatDateTime(note.updatedAt)}
    </Text>
  </Inline>
  <MarkdownContent content={note.content} {size} />
</article>
