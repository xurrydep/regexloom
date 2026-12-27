import { useRegexTesterStore } from "@/features/regex-tester/store";
import { useTranslation } from "@/lib/i18n";
import { useDebuggerRunner } from "../hooks/useDebuggerRunner";
import { flattenTree, formatPatternCaret } from "../lib/tree";
import { useRegexDebuggerStore } from "../store";

export function RegexDebuggerPage() {
  useDebuggerRunner();
  const { t } = useTranslation();
  const pattern = useRegexDebuggerStore((state) => state.pattern);
  const flags = useRegexDebuggerStore((state) => state.flags);
  const input = useRegexDebuggerStore((state) => state.input);
  const parseResult = useRegexDebuggerStore((state) => state.parseResult);
  const parseError = useRegexDebuggerStore((state) => state.parseError);
  const running = useRegexDebuggerStore((state) => state.running);
  const setPattern = useRegexDebuggerStore((state) => state.setPattern);
  const setFlags = useRegexDebuggerStore((state) => state.setFlags);
  const setInput = useRegexDebuggerStore((state) => state.setInput);
  const loadFromTester = useRegexDebuggerStore((state) => state.loadFromTester);

  const flat = parseResult ? flattenTree(parseResult.root) : [];
  const caret =
    parseError?.position !== undefined ? formatPatternCaret(pattern, parseError.position) : null;

  return (
    <div className="flex h-full min-h-0 flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold">{t("regexDebugger")}</h1>
        <button
          type="button"
          onClick={() => {
            const tester = useRegexTesterStore.getState();
            loadFromTester(tester.pattern, tester.flags, tester.input);
          }}
          className="rounded border border-border px-2 py-1 text-xs text-muted hover:bg-elevated hover:text-text"
        >
          {t("loadFromTester")}
        </button>
      </div>

      <div className="flex flex-col gap-2">
        <label htmlFor="debug-pattern" className="text-xs uppercase tracking-wider text-muted">
          {t("pattern")}
        </label>
        <input
          id="debug-pattern"
          value={pattern}
          onChange={(event) => setPattern(event.target.value)}
          placeholder={t("placeholderPattern")}
          spellCheck={false}
          className="rounded border border-border bg-elevated px-3 py-2 font-mono text-sm text-text outline-none focus:border-accent"
        />
        <label htmlFor="debug-flags" className="text-xs uppercase tracking-wider text-muted">
          {t("flags")} (i m s x)
        </label>
        <input
          id="debug-flags"
          value={flags}
          onChange={(event) => setFlags(event.target.value)}
          spellCheck={false}
          className="w-24 rounded border border-border bg-elevated px-3 py-1 font-mono text-sm text-text outline-none focus:border-accent"
        />
      </div>

      {running && <p className="text-xs text-muted">...</p>}

      {parseError && (
        <div className="rounded border border-border bg-elevated p-3 text-xs">
          <p className="font-semibold text-text">
            {t("parseError")} · {parseError.code}
          </p>
          <p className="mt-1 whitespace-pre-wrap text-muted">{parseError.message}</p>
          {caret && (
            <pre className="mt-2 overflow-x-auto font-mono text-text">
              {caret.before}
              <span className="text-accent">{caret.marker}</span>
              {caret.after}
            </pre>
          )}
        </div>
      )}

      <section className="flex min-h-0 flex-col gap-2">
        <h2 className="text-xs uppercase tracking-wider text-muted">{t("explanationTree")}</h2>
        <ul className="min-h-0 flex-1 overflow-auto rounded border border-border bg-elevated p-3 text-xs">
          {flat.map(({ node, depth }) => (
            <li
              key={node.id}
              style={{ paddingLeft: depth * 16 }}
              className="flex flex-col gap-0.5 border-b border-border/50 py-1 last:border-b-0"
            >
              <span className="font-mono text-text">
                {node.label}{" "}
                <span className="text-muted">
                  [{node.start}, {node.end})
                </span>
              </span>
              <span className="text-muted">{node.detail}</span>
            </li>
          ))}
          {!parseResult && !parseError && <li className="text-muted">{t("detailsPlaceholder")}</li>}
        </ul>
      </section>

      <div className="flex min-h-[100px] flex-col gap-2">
        <label htmlFor="debug-input" className="text-xs uppercase tracking-wider text-muted">
          {t("sampleText")}
        </label>
        <textarea
          id="debug-input"
          value={input}
          onChange={(event) => setInput(event.target.value)}
          placeholder={t("placeholderInput")}
          spellCheck={false}
          className="min-h-0 flex-1 resize-none rounded border border-border bg-elevated p-3 font-mono text-sm text-text outline-none focus:border-accent"
        />
      </div>
    </div>
  );
}
