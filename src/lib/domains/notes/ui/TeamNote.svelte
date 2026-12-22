<script lang="ts">
import { MarkdownContent } from "#core/markdown";
import { createTeamMembers, MemberAvatar } from "#domains/team";
import { formatDateTime } from "#shared/utils/timestamps.ts";
import type { TeamNote } from "../model/types";

/** The note that a teammate wrote and shares, with who they are: read only, tasks included. */
type TeamNoteProps = {
  note: TeamNote;
};
const { note }: TeamNoteProps = $props();

const members = createTeamMembers();
const author = $derived(members.nameOf(note.author));
</script>

<article class="note" aria-label={`Note of ${author}`}>
  <header class="header">
    <MemberAvatar name={author} />
    <span class="author">{author}</span>
    <time class="edited" datetime={note.updatedAt.toISOString()}>
      Edited {formatDateTime(note.updatedAt)}
    </time>
  </header>
  <MarkdownContent content={note.content} />
</article>

<style lang="postcss">
  @reference "tailwindcss";

  .note {
    @apply flex min-w-0 flex-col gap-2;
  }

  .header {
    @apply flex items-center gap-2;
  }

  .author {
    @apply min-w-0 truncate text-sm/5 font-medium text-white;
  }

  .edited {
    @apply ml-auto shrink-0 text-[11px]/4 text-slate-400;
  }
</style>
