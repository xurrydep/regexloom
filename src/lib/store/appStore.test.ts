import { beforeEach, describe, expect, it } from "vitest";
import { useAppStore } from "./appStore";

describe("appStore", () => {
  beforeEach(() => {
    useAppStore.setState({
      theme: "dark",
      activeModule: "regex-tester",
      panelSizes: { left: 240, right: 300 },
    });
  });

  it("clamps panel widths to allowed bounds", () => {
    useAppStore.getState().setPanelSize("left", 20);
    expect(useAppStore.getState().panelSizes.left).toBe(180);
    useAppStore.getState().setPanelSize("right", 9999);
    expect(useAppStore.getState().panelSizes.right).toBe(420);
  });

  it("updates theme and active module", () => {
    useAppStore.getState().setTheme("light");
    useAppStore.getState().setActiveModule("text-diff");
    expect(useAppStore.getState().theme).toBe("light");
    expect(useAppStore.getState().activeModule).toBe("text-diff");
  });
});
