import { create } from "zustand";

/**
 * The page each widget stack shows right now (stack instance id -> widget id),
 * so a click on the stack opens that widget's panel.
 */
interface StacksState {
  page: Record<string, string>;
  setPage: (stackId: string, widgetId: string) => void;
}

export const useStacks = create<StacksState>((set) => ({
  page: {},
  setPage: (stackId, widgetId) => set((s) => (s.page[stackId] === widgetId ? s : { page: { ...s.page, [stackId]: widgetId } })),
}));
