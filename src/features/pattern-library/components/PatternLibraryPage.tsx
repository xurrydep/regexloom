import { useRegexTesterStore } from "@/features/regex-tester/store";
import { useAppStore } from "@/lib/store/appStore";
import { useTranslation } from "@/lib/i18n";
import { type BuiltinPattern, type SavedPattern } from "@/lib/ipc/library";
import { usePatternLibrary } from "../hooks/usePatternLibrary";
import { categoriesOf, filterPatterns } from "../lib/filter";
import { usePatternLibraryStore } from "../store";
import { SavePatternForm } from "./SavePatternForm";

type Entry =
  | (BuiltinPattern & { key: string; source: "builtin" })
  | (SavedPattern & { key: string; source: "saved" });

export function PatternLibraryPage() {
  const { t } = useTranslation();
  const { createPattern, removePattern } = usePatternLibrary();
  const builtins = usePatternLibraryStore((state) => state.builtins);
  const saved = usePatternLibraryStore((state) => state.saved);
  const query = usePatternLibraryStore((state) => state.query);
  const category = usePatternLibraryStore((state) => state.category);
  const selectedKey = usePatternLibraryStore((state) => state.selectedKey);
  const error = usePatternLibraryStore((state) => state.error);
  const setQuery = usePatternLibraryStore((state) => state.setQuery);
  const setCategory = usePatternLibraryStore((state) => state.setCategory);
  const setSelectedKey = usePatternLibraryStore((state) => state.setSelectedKey);

  const entries: Entry[] = [
    ...builtins.map((pattern) => ({
      ...pattern,
      key: `builtin:${pattern.id}`,
      source: "builtin" as const,
    })),
    ...saved.map((pattern) => ({
      ...pattern,
      key: `saved:${pattern.id}`,
      source: "saved" as const,
    })),
  ];
  const categories = categoriesOf(entries);
  const visible = filterPatterns(entries, query, category);

  const openInTester = (entry: Entry) => {
    const tester = useRegexTesterStore.getState();
    tester.setPattern(entry.pattern);
    tester.setFlags(entry.flags);
    tester.setInput(entry.sampleText);
    useAppStore.getState().setActiveModule("regex-tester");
  };

  return (
    <div className="flex h-full min-h-0 flex-col gap-4">
      <h1 className="text-xl font-semibold">{t("patternLibrary")}</h1>

      {error && (
        <div className="rounded border border-border bg-elevated p-2 text-xs text-text">
          {error.code}: {error.message}
        </div>
      )}

      <SavePatternForm onCreate={createPattern} />

      <div className="flex flex-col gap-2">
        <input
          aria-label={t("search")}
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder={t("search")}
          className="rounded border border-border bg-elevated px-3 py-1.5 text-sm text-text outline-none focus:border-accent"
        />
        <div className="flex flex-wrap gap-1">
          {["all", ...categories].map((item) => (
            <button
              key={item}
              type="button"
              onClick={() => setCategory(item)}
              className={`rounded border px-2 py-0.5 text-xs ${
                category === item
                  ? "border-accent bg-accent/20 text-text"
                  : "border-border text-muted hover:bg-elevated"
              }`}
            >
              {item === "all" ? t("allCategories") : item}
            </button>
          ))}
        </div>
      </div>

      <ul className="min-h-0 flex-1 overflow-auto rounded border border-border bg-elevated p-2 text-xs">
        {visible.map((entry) => (
          <li
            key={entry.key}
            className={`flex items-center justify-between gap-2 rounded px-2 py-1.5 ${
              selectedKey === entry.key ? "bg-surface" : ""
            }`}
          >
            <button
              type="button"
              onClick={() => setSelectedKey(entry.key)}
              className="min-w-0 flex-1 text-left"
            >
              <span className="font-medium text-text">{entry.name}</span>
              <span className="ml-2 text-muted">
                {entry.category} · {entry.source === "builtin" ? t("builtIn") : t("custom")}
              </span>
              <span className="block truncate font-mono text-[11px] text-muted">
                {entry.pattern}
              </span>
            </button>
            <div className="flex shrink-0 gap-1">
              <button
                type="button"
                onClick={() => openInTester(entry)}
                className="rounded border border-border px-2 py-0.5 text-text hover:bg-surface"
              >
                {t("openInTester")}
              </button>
              {entry.source === "saved" && (
                <button
                  type="button"
                  onClick={() => void removePattern(entry.id)}
                  className="rounded border border-border px-2 py-0.5 text-muted hover:bg-surface"
                >
                  {t("delete")}
                </button>
              )}
            </div>
          </li>
        ))}
        {visible.length === 0 && <li className="p-2 text-muted">{t("noPatterns")}</li>}
      </ul>
    </div>
  );
}
