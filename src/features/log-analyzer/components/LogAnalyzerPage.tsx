import { type TranslationKey, useTranslation } from "@/lib/i18n";
import { useLogAnalyzerStore } from "../store";
import type { LevelFilter } from "../store";

const FILTERS: readonly LevelFilter[] = ["all", "debug", "info", "warning", "error", "critical"];

const FILTER_LABELS: Record<LevelFilter, TranslationKey> = {
  all: "all",
  debug: "debug",
  info: "info",
  warning: "warning",
  error: "error",
  critical: "critical",
};

export function LogAnalyzerPage() {
  const { t } = useTranslation();
  const path = useLogAnalyzerStore((state) => state.path);
  const filter = useLogAnalyzerStore((state) => state.filter);
  const pattern = useLogAnalyzerStore((state) => state.pattern);
  const entries = useLogAnalyzerStore((state) => state.entries);
  const counts = useLogAnalyzerStore((state) => state.counts);
  const error = useLogAnalyzerStore((state) => state.error);
  const running = useLogAnalyzerStore((state) => state.running);
  const setPath = useLogAnalyzerStore((state) => state.setPath);
  const setFilter = useLogAnalyzerStore((state) => state.setFilter);
  const setPattern = useLogAnalyzerStore((state) => state.setPattern);
  const load = useLogAnalyzerStore((state) => state.load);
  const exportText = useLogAnalyzerStore((state) => state.exportText);

  return (
    <div className="flex h-full min-h-0 flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold">{t("logAnalyzer")}</h1>
        <button
          type="button"
          onClick={() => {
            const text = exportText();
            if (text) void navigator.clipboard.writeText(text);
          }}
          className="rounded border border-border px-2 py-1 text-xs text-muted hover:bg-elevated"
        >
          {t("export")}
        </button>
      </div>

      <div className="flex flex-col gap-2">
        <label htmlFor="log-path" className="text-xs uppercase tracking-wider text-muted">
          {t("logFilePath")}
        </label>
        <div className="flex gap-2">
          <input
            id="log-path"
            value={path}
            onChange={(event) => setPath(event.target.value)}
            placeholder={t("enterLogPath")}
            spellCheck={false}
            className="flex-1 rounded border border-border bg-elevated px-3 py-2 font-mono text-sm text-text outline-none focus:border-accent"
          />
          <button
            type="button"
            onClick={() => void load()}
            disabled={running}
            className="rounded border border-border px-3 py-1 text-xs text-primary hover:bg-elevated"
          >
            {t("loadLogs")}
          </button>
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <span className="text-xs uppercase tracking-wider text-muted">{t("levelFilter")}</span>
        {FILTERS.map((value) => (
          <button
            key={value}
            type="button"
            onClick={() => setFilter(value)}
            className={`rounded border px-2 py-0.5 text-xs ${
              filter === value
                ? "border-accent bg-accent/20 text-text"
                : "border-border text-muted hover:bg-elevated"
            }`}
          >
            {t(FILTER_LABELS[value])}
          </button>
        ))}
      </div>

      <div className="flex flex-col gap-2">
        <label htmlFor="log-pattern" className="text-xs uppercase tracking-wider text-muted">
          {t("searchPattern")}
        </label>
        <input
          id="log-pattern"
          value={pattern}
          onChange={(event) => setPattern(event.target.value)}
          placeholder={t("enterRegexPattern")}
          spellCheck={false}
          className="rounded border border-border bg-elevated px-3 py-2 font-mono text-sm text-text outline-none focus:border-accent"
        />
      </div>

      <div className="flex flex-wrap gap-3 text-xs text-muted">
        {Object.entries(counts).map(([level, count]) => (
          <span key={level}>
            {level}: {count}
          </span>
        ))}
        <span>{entries.length}</span>
      </div>

      {error && <p className="text-xs text-error">{error.message}</p>}

      <div className="min-h-0 flex-1 overflow-auto rounded border border-border bg-elevated p-3 font-mono text-xs">
        {entries.length === 0 ? (
          <p className="text-muted">{t("noLogs")}</p>
        ) : (
          entries.map((entry, index) => (
            <div key={index} className="py-0.5">
              <span className="text-muted">{entry.timestamp} </span>
              <span className="text-accent">[{entry.level}]</span> {entry.message}
            </div>
          ))
        )}
      </div>
    </div>
  );
}
