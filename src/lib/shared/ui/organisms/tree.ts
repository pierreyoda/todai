/** An item of a tree, with those under it. */
export type TreeNode<Item> = Item & {
  id: string;
  label: string;
  children?: readonly TreeNode<Item>[];
};

/** A row of a tree: an item in view, and where it is. */
export type TreeRow<Item> = {
  node: TreeNode<Item>;
  /** From 1. */
  level: number;
  /** Among the items of the same parent, from 1. */
  position: number;
  siblings: number;
  hasChildren: boolean;
  isExpanded: boolean;
  parentId: string | null;
};

/** The items in view, from top to bottom: not those under a closed one. */
export const visibleRows = <Item>(
  nodes: readonly TreeNode<Item>[],
  expanded: readonly string[],
  parentId: string | null = null,
  level = 1,
): TreeRow<Item>[] =>
  nodes.flatMap((node, index) => {
    const children = node.children ?? [];
    const isExpanded = children.length > 0 && expanded.includes(node.id);
    return [
      {
        node,
        level,
        position: index + 1,
        siblings: nodes.length,
        hasChildren: children.length > 0,
        isExpanded,
        parentId,
      },
      ...(isExpanded
        ? visibleRows(children, expanded, node.id, level + 1)
        : []),
    ];
  });

/** What a key does from the row at `index`: moves the focus, or opens or closes its item. */
export type TreeAction =
  | { type: "focus"; index: number }
  | { type: "expand" | "collapse"; id: string };

/** Null if the key isn't for the tree, or if there is nowhere to go. */
export const treeAction = <Item>(
  key: string,
  index: number,
  rows: readonly TreeRow<Item>[],
): TreeAction | null => {
  const row = rows[index];
  if (!row) return null;
  const focus = (next: number): TreeAction | null =>
    next >= 0 && next < rows.length && next !== index
      ? { type: "focus", index: next }
      : null;

  switch (key) {
    case "ArrowDown":
      return focus(index + 1);
    case "ArrowUp":
      return focus(index - 1);
    case "Home":
      return focus(0);
    case "End":
      return focus(rows.length - 1);
    case "ArrowRight":
      if (!row.hasChildren) return null;
      return row.isExpanded
        ? focus(index + 1)
        : { type: "expand", id: row.node.id };
    case "ArrowLeft":
      return row.isExpanded
        ? { type: "collapse", id: row.node.id }
        : focus(rows.findIndex(({ node }) => node.id === row.parentId));
    default: {
      // A letter goes to the next item that starts with it
      if (key.length !== 1 || !key.trim()) return null;
      const letter = key.toLowerCase();
      for (let step = 1; step < rows.length; step++) {
        const next = (index + step) % rows.length;
        if (rows[next].node.label.toLowerCase().startsWith(letter)) {
          return focus(next);
        }
      }
      return null;
    }
  }
};
