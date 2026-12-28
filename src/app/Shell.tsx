import { JsonToolsPage } from "@/features/json-tools";
import { LogAnalyzerPage } from "@/features/log-analyzer";
import { PatternLibraryDetails, PatternLibraryPage } from "@/features/pattern-library";
import { MatchStepsPanel, RegexDebuggerPage } from "@/features/regex-debugger";
import { MatchDetails, RegexTesterPage } from "@/features/regex-tester";
import { TextDiffPage } from "@/features/text-diff";
import { TextToolsPage } from "@/features/text-tools";
import { useTranslation } from "@/lib/i18n";
import { useAppStore } from "@/lib/store/appStore";
import type { ModuleKey } from "./modules";
import { MODULES } from "./modules";

const IMPLEMENTED_MODULES: ReadonlySet<ModuleKey> = new Set([
  "regex-tester",
  "regex-debugger",
  "pattern-library",
  "text-diff",
  "text-tools",
  "json-tools",
  "log-analyzer",
]);

export function Shell() {
  const { t, setLanguage } = useTranslation();
  const theme = useAppStore((state) => state.theme);
  const setTheme = useAppStore((state) => state.setTheme);
  const activeModule = useAppStore((state) => state.activeModule);
  const setActiveModule = useAppStore((state) => state.setActiveModule);
  const panelSizes = useAppStore((state) => state.panelSizes);
  const setPanelSize = useAppStore((state) => state.setPanelSize);

  const selected = MODULES.find((module) => module.key === activeModule);
  const ready = IMPLEMENTED_MODULES.has(activeModule);

  return (
    <div className="flex h-screen flex-col bg-surface text-text" data-theme={theme}>
      <header className="flex h-11 items-center justify-between border-b border-border px-4 text-sm">
        <span className="font-semibold tracking-wide">RegexLoom</span>
        <div className="flex items-center gap-3">
          <button
            type="button"
            onClick={() => setLanguage("en")}
            className="text-muted hover:text-text"
          >
            EN
          </button>
          <button
            type="button"
            onClick={() => setLanguage("tr")}
            className="text-muted hover:text-text"
          >
            TR
          </button>
          <button
            type="button"
            onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            className="rounded border border-border px-2 py-1 text-xs hover:bg-elevated"
          >
            {theme === "dark" ? t("themeLight") : t("themeDark")}
          </button>
        </div>
      </header>

      <div className="flex min-h-0 flex-1">
        <aside
          style={{ width: panelSizes.left }}
          className="shrink-0 overflow-y-auto border-r border-border p-3"
        >
          <p className="mb-2 text-xs uppercase tracking-wider text-muted">{t("modules")}</p>
          <nav className="flex flex-col gap-1">
            {MODULES.map((module) => (
              <button
                key={module.key}
                type="button"
                onClick={() => setActiveModule(module.key)}
                className={`flex items-center justify-between rounded px-2 py-1.5 text-left text-sm ${
                  activeModule === module.key
                    ? "bg-elevated text-text"
                    : "text-muted hover:bg-elevated/60"
                }`}
              >
                <span>{t(module.labelKey)}</span>
                {!IMPLEMENTED_MODULES.has(module.key) && (
                  <span className="text-[10px] uppercase text-muted/70">{t("planned")}</span>
                )}
              </button>
            ))}
          </nav>
        </aside>

        <ResizeHandle onResize={(delta) => setPanelSize("left", panelSizes.left + delta)} />

        <main className="min-w-0 flex-1 overflow-y-auto p-6">
          {activeModule === "regex-tester" && <RegexTesterPage />}
          {activeModule === "regex-debugger" && <RegexDebuggerPage />}
          {activeModule === "pattern-library" && <PatternLibraryPage />}
          {activeModule === "text-diff" && <TextDiffPage />}
          {activeModule === "text-tools" && <TextToolsPage />}
          {activeModule === "json-tools" && <JsonToolsPage />}
          {activeModule === "log-analyzer" && <LogAnalyzerPage />}
          {!ready && (
            <>
              <h1 className="text-xl font-semibold">
                {selected ? t(selected.labelKey) : t("workspace")}
              </h1>
              <p className="mt-2 max-w-xl text-sm text-muted">{t("plannedNotice")}</p>
            </>
          )}
        </main>

        <ResizeHandle onResize={(delta) => setPanelSize("right", panelSizes.right - delta)} />

        <aside
          style={{ width: panelSizes.right }}
          className="shrink-0 overflow-y-auto border-l border-border p-3"
        >
          {activeModule === "regex-tester" && <MatchDetails />}
          {activeModule === "regex-debugger" && <MatchStepsPanel />}
          {activeModule === "pattern-library" && <PatternLibraryDetails />}
          {!ready && (
            <>
              <p className="mb-2 text-xs uppercase tracking-wider text-muted">{t("details")}</p>
              <p className="text-sm text-muted">{t("detailsPlaceholder")}</p>
            </>
          )}
        </aside>
      </div>
    </div>
  );
}

function ResizeHandle({ onResize }: { onResize: (delta: number) => void }) {
  return (
    <hr
      onPointerDown={(event) => {
        const startX = event.clientX;
        const move = (moveEvent: PointerEvent) => onResize(moveEvent.clientX - startX);
        const stop = () => {
          window.removeEventListener("pointermove", move);
          window.removeEventListener("pointerup", stop);
        };
        window.addEventListener("pointermove", move);
        window.addEventListener("pointerup", stop);
      }}
      className="w-1 cursor-col-resize border-0 bg-border hover:bg-accent"
    />
  );
}
