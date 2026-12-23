<script lang="ts">
import type { ClassValue } from "svelte/elements";

type IconViewColumnsProps = {
  class?: ClassValue;
};
const { class: extraClass }: IconViewColumnsProps = $props();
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
    d="M4.5 4.5h3a.75.75 0 0 1 .75.75v13.5a.75.75 0 0 1-.75.75h-3a.75.75 0 0 1-.75-.75V5.25a.75.75 0 0 1 .75-.75Zm6 0h3a.75.75 0 0 1 .75.75v6a.75.75 0 0 1-.75.75h-3a.75.75 0 0 1-.75-.75v-6a.75.75 0 0 1 .75-.75Zm6 0h3a.75.75 0 0 1 .75.75v9.75a.75.75 0 0 1-.75.75h-3a.75.75 0 0 1-.75-.75V5.25a.75.75 0 0 1 .75-.75Z"
  />
</svg>
