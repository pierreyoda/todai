const ITEM = 'li, tr, [role="listitem"]';
const CONTROL =
  'a[href], button, input, select, textarea, summary, [tabindex]:not([tabindex="-1"])';

/** An item that contains the focus, and its place among the others. */
type Place = { item: Element; list: Element; index: number };

type KeepFocusOptions = {
  /** Finds an item again if it's in another list now, e.g. a completed one: a selector, from what the item was. */
  sameAs?: (item: Element) => string | undefined;
};

const controlsOf = (container: Element): HTMLElement[] =>
  [...container.querySelectorAll<HTMLElement>(CONTROL)].filter(
    (it) =>
      it.tabIndex >= 0 &&
      !it.matches(":disabled") &&
      !it.closest("[inert]") &&
      it.checkVisibility(),
  );

/** The items that contain `element`, from the closest. */
const placesOf = (element: Element): Place[] => {
  const places: Place[] = [];
  let item = element.closest(ITEM);
  while (item?.parentElement) {
    const list = item.parentElement;
    places.push({ item, list, index: [...list.children].indexOf(item) });
    item = list.closest(ITEM);
  }
  return places;
};

/**
 * The page loses the focus with the item that has it, e.g. once it's deleted: gives it to the next item, or to the
 * previous one if there is none after it. The one of a page or of a modal that closes isn't its concern.
 *
 * To be called once, for the whole application. Returns how to stop.
 */
export const keepFocus = ({ sameAs }: KeepFocusOptions = {}): (() => void) => {
  let places: Place[] = [];
  /** Which one of the controls of the item had the focus. */
  let rank = 0;
  let same: string | undefined;
  let page = "";

  const forget = () => {
    places = [];
  };
  const onFocusIn = ({ target }: FocusEvent) => {
    places = target instanceof Element ? placesOf(target) : [];
    const [closest] = places;
    if (!closest) return;
    rank = controlsOf(closest.item).indexOf(target as HTMLElement);
    same = sameAs?.(closest.item);
    page = location.pathname;
  };

  const focusIn = (item: Element | null | undefined): boolean => {
    if (!item) return false;
    const controls = controlsOf(item);
    const control = controls[rank] ?? controls[0];
    control?.focus();
    return !!control;
  };

  const restore = () => {
    if (!places.length || places[0].item.isConnected) return;
    const lost = places;
    forget();
    // The user, or a closed menu, already moved it
    if (document.activeElement !== document.body) return;
    // The next page gives it to its title
    if (location.pathname !== page) return;
    if (same && focusIn(document.querySelector(same))) return;

    for (const { item, list, index } of lost) {
      // Its last item is gone, but not what contains the list
      if (item.isConnected && focusIn(item)) return;
      if (!list.isConnected) continue;
      const after = [...list.children].slice(index);
      const before = [...list.children].slice(0, index).reverse();
      if ([...after, ...before].some(focusIn)) return;
    }
  };

  const observer = new MutationObserver(restore);
  observer.observe(document.body, { childList: true, subtree: true });
  document.addEventListener("focusin", onFocusIn);
  document.addEventListener("pointerdown", forget, true);
  return () => {
    observer.disconnect();
    document.removeEventListener("focusin", onFocusIn);
    document.removeEventListener("pointerdown", forget, true);
  };
};
