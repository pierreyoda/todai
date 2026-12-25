import { describe, expect, it } from "vitest";
import { type TreeNode, treeAction, visibleRows } from "./tree";

const nodes: TreeNode<object>[] = [
  {
    id: "harbor",
    label: "Harbor",
    children: [
      { id: "crane", label: "Crane" },
      { id: "dock", label: "Dock", children: [{ id: "rope", label: "Rope" }] },
    ],
  },
  { id: "lighthouse", label: "Lighthouse" },
];
const ids = (expanded: string[]) =>
  visibleRows(nodes, expanded).map(({ node }) => node.id);

describe("visibleRows", () => {
  it("leaves out what's under a closed item, even if it's open itself", () => {
    expect(ids([])).toEqual(["harbor", "lighthouse"]);
    expect(ids(["dock"])).toEqual(["harbor", "lighthouse"]);
    expect(ids(["harbor", "dock"])).toEqual([
      "harbor",
      "crane",
      "dock",
      "rope",
      "lighthouse",
    ]);
  });

  it("tells where each item is", () => {
    expect(visibleRows(nodes, ["harbor"])[2]).toMatchObject({
      level: 2,
      position: 2,
      siblings: 2,
      hasChildren: true,
      isExpanded: false,
      parentId: "harbor",
    });
  });
});

describe("treeAction", () => {
  const rows = visibleRows(nodes, ["harbor"]);

  it("moves between the rows, within the tree", () => {
    expect(treeAction("ArrowDown", 0, rows)).toEqual({
      type: "focus",
      index: 1,
    });
    expect(treeAction("ArrowUp", 0, rows)).toBeNull();
    expect(treeAction("End", 0, rows)).toEqual({ type: "focus", index: 3 });
    expect(treeAction("ArrowDown", 3, rows)).toBeNull();
  });

  it("opens an item with the right arrow, then goes in it", () => {
    expect(treeAction("ArrowRight", 2, rows)).toEqual({
      type: "expand",
      id: "dock",
    });
    expect(treeAction("ArrowRight", 0, rows)).toEqual({
      type: "focus",
      index: 1,
    });
    expect(treeAction("ArrowRight", 1, rows)).toBeNull();
  });

  it("closes an item with the left arrow, or goes to its parent", () => {
    expect(treeAction("ArrowLeft", 0, rows)).toEqual({
      type: "collapse",
      id: "harbor",
    });
    expect(treeAction("ArrowLeft", 2, rows)).toEqual({
      type: "focus",
      index: 0,
    });
    expect(treeAction("ArrowLeft", 3, rows)).toBeNull();
  });

  it("goes to the next item that starts with a letter", () => {
    expect(treeAction("l", 0, rows)).toEqual({ type: "focus", index: 3 });
    expect(treeAction("C", 3, rows)).toEqual({ type: "focus", index: 1 });
    expect(treeAction("z", 0, rows)).toBeNull();
    expect(treeAction(" ", 0, rows)).toBeNull();
  });
});
