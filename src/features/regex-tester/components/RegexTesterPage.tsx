import { type TranslationKey, useTranslation } from "@/lib/i18n";
import { useRegexRunner } from "../hooks/useRegexRunner";
import { useRegexTesterStore } from "../store";
import { PreviewPane } from "./PreviewPane";

const FLAG_LABELS: Record<string, TranslationKey> = {
  i: "flagI",
  m: "flagM",
  s: "flagS",
  x: "flagX",
};

export function RegexTesterPage() {
  useRegexRunner();
  const { t } = useTranslation();
  const pattern = useRegexTesterStore((state) => state.pattern);
  const flags = useRegexTesterStore((state) => state.flags);
  const input = useRegexTesterStore((state) => state.input);
  const capabilities = useRegexTesterStore((state) => state.capabilities);
  const running = useRegexTesterStore((state) => state.running);
  const setPattern = useRegexTesterStore((state) => state.setPattern);
  const setInput = useRegexTesterStore((state) => state.setInput);
  const toggleFlag = useRegexTesterStore((state) => state.toggleFlag);
  const clear = useRegexTesterStore((state) => state.clear);

  return (
    <div className="flex h-full min-h-0 flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold">{t("regexTester")}</h1>
        <button
          type="button"
          onClick={clear}
          className="rounded border border-border px-2 py-1 text-xs text-muted hover:bg-elevated hover:text-text"
        >
          {t("clear")}
        </button>
      </div>

      <div className="flex flex-col gap-2">
        <label htmlFor="regex-pattern" className="text-xs uppercase tracking-wider text-muted">
          {t("pattern")}
        </label>
        <input
          id="regex-pattern"
          value={pattern}
          onChange={(event) => setPattern(event.target.value)}
          placeholder={t("placeholderPattern")}
          spellCheck={false}
          className="rounded border border-border bg-elevated px-3 py-2 font-mono text-sm text-text outline-none focus:border-accent"
        />
        <div className="flex flex-wrap items-center gap-2">
          <span className="text-xs uppercase tracking-wider text-muted">{t("flags")}</span>
          {capabilities?.supportedFlags.map((flag) => {
            const labelKey = FLAG_LABELS[flag];
            const active = flags.includes(flag);
            return (
              <button
                key={flag}
                type="button"
                title={labelKey ? t(labelKey) : flag}
                aria-pressed={active}
                onClick={() => toggleFlag(flag)}
                className={`rounded border px-2 py-0.5 font-mono text-xs ${
                  active
                    ? "border-accent bg-accent/20 text-text"
                    : "border-border text-muted hover:bg-elevated"
                }`}
              >
                {flag}
              </button>
            );
          })}
          {running && <span className="text-xs text-muted">...</span>}
        </div>
      </div>

      <div className="flex min-h-0 flex-1 flex-col gap-2">
        <label htmlFor="regex-input" className="text-xs uppercase tracking-wider text-muted">
          {t("input")}
        </label>
        <textarea
          id="regex-input"
          value={input}
          onChange={(event) => setInput(event.target.value)}
          placeholder={t("placeholderInput")}
          spellCheck={false}
          className="min-h-0 flex-1 resize-none rounded border border-border bg-elevated p-3 font-mono text-sm text-text outline-none focus:border-accent"
        />
      </div>

      <PreviewPane />
    </div>
  );
}
