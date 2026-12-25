<script lang="ts">
import Avatar from "#shared/ui/atoms/Avatar.svelte";
import { HUES } from "#shared/ui/props.ts";
import Specimen from "../../Specimen.svelte";

const SIZES = ["xs", "sm", "md", "lg"] as const;
/** Two bands of gray. */
const IMAGE =
  "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 2 2'%3E%3Cpath fill='gray' d='M0 0h2v1H0z'/%3E%3Cpath fill='silver' d='M0 1h2v1H0z'/%3E%3C/svg%3E";
</script>

<Specimen title="People">
  {#each SIZES as size (size)}<Avatar name="Mona Octocat" {size} />{/each}
</Specimen>

<Specimen title="In the color of each one">
  {#each HUES as hue (hue)}<Avatar name="Mona Octocat" size="md" {hue} />{/each}
  <Avatar name="Mona Octocat" size="md" tone="accent" highlighted />
</Specimen>

<Specimen title="Workspaces">
  {#each SIZES as size (size)}<Avatar name="Harbor" shape="square" {size} />{/each}
</Specimen>

<Specimen title="With a picture, or one that can't be loaded">
  <Avatar name="Mona Octocat" image={IMAGE} size="lg" />
  <Avatar name="Harbor" image={IMAGE} shape="square" size="lg" />
  <Avatar name="Mona Octocat" image="data:," size="lg" />
</Specimen>

<Specimen title="Highlighted, and with its own words">
  <Avatar name="Mona Octocat" highlighted label="You" />
  <Avatar name={null} label="Nobody" />
  <Avatar name="Hubot" size="md" label="Assigned to Hubot" />
</Specimen>
