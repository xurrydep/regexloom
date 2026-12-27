import { create } from "zustand";
import type { ModuleKey } from "@/app/modules";

export type Theme = "dark" | "light";
export type PanelKey = "left" | "right";

export interface AppState {
  theme: Theme;
  activeModule: ModuleKey;
  panelSizes: Record<PanelKey, number>;
  setTheme: (theme: Theme) => void;
  setActiveModule: (module: ModuleKey) => void;
  setPanelSize: (panel: PanelKey, width: number) => void;
}

const MIN_PANEL = 180;
const MAX_PANEL = 420;

const clamp = (value: number) => Math.max(MIN_PANEL, Math.min(MAX_PANEL, Math.round(value)));

export const useAppStore = create<AppState>()((set) => ({
  theme: "dark",
  activeModule: "regex-tester",
  panelSizes: { left: 240, right: 300 },
  setTheme: (theme) => set({ theme }),
  setActiveModule: (activeModule) => set({ activeModule }),
  setPanelSize: (panel, width) =>
    set((state) => ({ panelSizes: { ...state.panelSizes, [panel]: clamp(width) } })),
}));
