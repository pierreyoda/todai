import { expect, test } from "@playwright/test";
import { openPreview } from "../preview";

test("Field ties its label, hint and error to its control", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/Field");
  const harbor = preview.getByRole("textbox", { name: "Harbor" });
  await expect(harbor).toHaveAccessibleDescription(
    "There is no such harbor Where it sails from",
  );
  await expect(harbor).toHaveAttribute("aria-invalid", "true");
  const name = preview.getByRole("textbox", { name: "Name" });
  await expect(name).toHaveAttribute("required");
  await expect(name).not.toHaveAttribute("aria-invalid");
});
