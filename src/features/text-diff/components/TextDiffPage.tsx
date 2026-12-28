import { useTranslation } from "@/lib/i18n";
import type { DiffGranularity, DiffRowKind } from "@/lib/ipc/text";
import { useTextDiffStore } from "../store";

const GRANULARITIES: readonly DiffGranularity[] = ["line", "word", "char"];

const ROW_COLORS: Record<DiffRowKind, string> = {
  equal: "bg-elevated/30",
  insert: "bg-accent/10 text-accent",
  delete: "bg-error/10 text-error",
  replace: "bg-warning/10 text-warning",
};

export function TextDiffPage() {
  const { t } = useTranslation();
  const left = useTextDiffStore((state) => state.left);
  const right = useTextDiffStore((state) => state.right);
  const granularity = useTextDiffStore((state) => state.granularity);
  const ignoreWhitespace = useTextDiffStore((state) => state.ignoreWhitespace);
  const ignoreCase = useTextDiffStore((state) => state.ignoreCase);
  const showUnified = useTextDiffStore((state) => state.showUnified);
  const result = useTextDiffStore((state) => state.result);
  const error = useTextDiffStore((state) => state.error);
  const running = useTextDiffStore((state) => state.running);
  const setLeft = useTextDiffStore((state) => state.setLeft);
  const setRight = useTextDiffStore((state) => state.setRight);
  const setGranularity = useTextDiffStore((state) => state.setGranularity);
  const setIgnoreWhitespace = useTextDiffStore((state) => state.setIgnoreWhitespace);
  const setIgnoreCase = useTextDiffStore((state) => state.setIgnoreCase);
  const setShowUnified = useTextDiffStore((state) => state.setShowUnified);
  const run = useTextDiffStore((state) => state.run);

  return (
    <div className="flex h-full min-h-0 flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold">{t("textDiff")}</h1>
        <button
          type="button"
          onClick={() => void run()}
          disabled={running}
          className="rounded border border-border px-3 py-1 text-xs text-primary hover:bg-elevated"
        >
          {t("compare")}
        </button>
      </div>

      <div className="grid min-h-0 flex-1 grid-cols-2 gap-3">
        <div className="flex flex-col gap-2">
          <label htmlFor="diff-left" className="text-xs uppercase tracking-wider text-muted">
            {t("leftSide")}
          </label>
          <textarea
            id="diff-left"
            value={left}
            onChange={(event) => setLeft(event.target.value)}
            placeholder={t("enterText")}
            spellCheck={false}
            className="min-h-0 flex-1 resize-none rounded border border-border bg-elevated p-3 font-mono text-sm text-text outline-none focus:border-accent"
          />
        </div>
        <div className="flex flex-col gap-2">
          <label htmlFor="diff-right" className="text-xs uppercase tracking-wider text-muted">
            {t("rightSide")}
          </label>
          <textarea
            id="diff-right"
            value={right}
            onChange={(event) => setRight(event.target.value)}
            placeholder={t("enterText")}
            spellCheck={false}
            className="min-h-0 flex-1 resize-none rounded border border-border bg-elevated p-3 font-mono text-sm text-text outline-none focus:border-accent"
          />
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-3">
        <span className="text-xs uppercase tracking-wider text-muted">{t("granularity")}</span>
        {GRANULARITIES.map((value) => (
          <button
            key={value}
            type="button"
            onClick={() => setGranularity(value)}
            className={`rounded border px-2 py-0.5 text-xs ${
              granularity === value
                ? "border-accent bg-accent/20 text-text"
                : "border-border text-muted hover:bg-elevated"
            }`}
          >
            {t(value)}
          </button>
        ))}
        <label className="flex items-center gap-1 text-xs text-muted">
          <input
            type="checkbox"
            checked={ignoreWhitespace}
            onChange={(event) => setIgnoreWhitespace(event.target.checked)}
          />
          {t("ignoreWhitespace")}
        </label>
        <label className="flex items-center gap-1 text-xs text-muted">
          <input
            type="checkbox"
            checked={ignoreCase}
            onChange={(event) => setIgnoreCase(event.target.checked)}
          />
          {t("ignoreCase")}
        </label>
      </div>

      {error && <p className="text-xs text-error">{error.message}</p>}

      {result && (
        <div className="flex max-h-72 flex-col gap-2 rounded border border-border p-3">
          <div className="flex items-center justify-between text-xs">
            <div className="flex gap-3">
              <span className="text-accent">+{result.added}</span>
              <span className="text-error">-{result.removed}</span>
              <span className="text-muted">{result.unchanged}</span>
              {result.truncated && <span className="text-warning">...</span>}
            </div>
            <button
              type="button"
              onClick={() => setShowUnified(!showUnified)}
              className="text-muted hover:underline"
            >
              {showUnified ? t("hideUnified") : t("showUnified")}
            </button>
          </div>
          {showUnified ? (
            <pre className="overflow-auto font-mono text-xs text-text">{result.unified}</pre>
          ) : (
            <div className="overflow-auto">
              {result.rows.map((row, index) => (
                <div
                  key={index}
                  className={`px-2 py-0.5 font-mono text-xs ${ROW_COLORS[row.kind]}`}
                >
                  <span className="text-muted">{row.leftLine ?? " "}</span>{" "}
                  <span className="text-muted">{row.rightLine ?? " "}</span>{" "}
                  <span>{row.leftText}</span>
                  {row.kind === "replace" && <span> → {row.rightText}</span>}
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
