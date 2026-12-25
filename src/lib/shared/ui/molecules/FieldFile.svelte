<script lang="ts" module>
import type { FieldTextProps } from "./FieldText.svelte";

/** The native attributes go to its `<input>`. */
export type FieldFileProps = Omit<
  FieldTextProps,
  "type" | "trailing" | "leading" | "mono"
> & {
  /** What its path is: a file that exists, one to create, or a folder. */
  mode?: "open" | "save" | "folder";
  /** Opens the dialog of the system: returns the path picked, or nothing to keep the current one. */
  onBrowse: () => Promise<string | null | undefined>;
  /** Bindable: whether the dialog is open. */
  browsing?: boolean;
  /** Name of the button that opens the dialog: that of its mode by default. */
  browseLabel?: string;
};
</script>

<script lang="ts">
  import IconButton from "../atoms/IconButton.svelte";
  import IconFolderOpen from "../icons/IconFolderOpen.svelte";
  import FieldText from "./FieldText.svelte";

  const BROWSE_LABELS = {
    open: "Choose a file",
    save: "Choose where to save it",
    folder: "Choose a folder",
  };

  /** A path, typed or picked. */
  let {
    value = $bindable(""),
    ref = $bindable(),
    mode = "open",
    onBrowse,
    browsing = $bindable(false),
    browseLabel = BROWSE_LABELS[mode],
    ...fieldProps
  }: FieldFileProps = $props();

  const browse = async () => {
    browsing = true;
    try {
      const picked = await onBrowse();
      if (picked) value = picked;
    } finally {
      browsing = false;
    }
  };
</script>

<FieldText
  autocomplete="off"
  autocapitalize="off"
  spellcheck={false}
  {...fieldProps}
  mono
  bind:value
  bind:ref
>
  {#snippet trailing()}
    <IconButton
      icon={IconFolderOpen}
      label={browseLabel}
      pending={browsing}
      disabled={fieldProps.disabled}
      onclick={browse}
    />
  {/snippet}
</FieldText>
