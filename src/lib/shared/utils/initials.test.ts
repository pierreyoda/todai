import { expect, it } from "vitest";
import { initials } from "./initials";

it("takes the first letters of the first and last words", () => {
  expect(initials("Mona Lisa Octocat")).toBe("MO");
  expect(initials("octocat")).toBe("O");
  expect(initials("the-octocat")).toBe("TO");
  expect(initials("élodie")).toBe("É");
  expect(initials("")).toBe("?");
});
