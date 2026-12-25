<script lang="ts">
import type { ClassValue } from "svelte/elements";

type IconRingProps = {
  class?: ClassValue;
};
const { class: extraClass }: IconRingProps = $props();
</script>

<!-- Small, to be as heavy as a dot next to words -->
<svg
  xmlns="http://www.w3.org/2000/svg"
  fill="none"
  viewBox="0 0 24 24"
  stroke-width="3.5"
  stroke="currentColor"
  aria-hidden="true"
  class={["size-4", extraClass]}
>
  <circle cx="12" cy="12" r="5.5" />
</svg>
