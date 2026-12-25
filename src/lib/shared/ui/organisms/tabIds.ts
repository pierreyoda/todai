/** The IDs that connect a tab to its content, whether `Tabs` or its parent draws this content. */
export const tabId = (id: string, value: string) => `${id}-${value}-tab`;
export const tabPanelId = (id: string, value: string) => `${id}-${value}`;
