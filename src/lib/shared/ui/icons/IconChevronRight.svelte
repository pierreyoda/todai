<script lang="ts">
import type { ClassValue } from "svelte/elements";

type IconChevronRightProps = {
  class?: ClassValue;
};
const { class: extraClass }: IconChevronRightProps = $props();
</script>

<svg
  xmlns="http://www.w3.org/2000/svg"
  fill="none"
  viewBox="0 0 24 24"
  stroke-width="1.5"
  stroke="currentColor"
  class={["size-4", extraClass]}
>
  <path
    stroke-linecap="round"
    stroke-linejoin="round"
    d="m8.25 4.5 7.5 7.5-7.5 7.5"
  />
</svg>
