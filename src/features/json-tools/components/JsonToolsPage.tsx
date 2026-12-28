import { type TranslationKey, useTranslation } from "@/lib/i18n";
import { useJsonToolsStore } from "../store";
import type { JsonAction } from "../store";

const ACTION_LABELS: Record<JsonAction, TranslationKey> = {
  format: "jsonFormat",
  minify: "jsonMinify",
  tree: "jsonTree",
  toCsv: "jsonToCsv",
};

const ACTIONS = Object.keys(ACTION_LABELS) as JsonAction[];

export function JsonToolsPage() {
  const { t } = useTranslation();
  const input = useJsonToolsStore((state) => state.input);
  const output = useJsonToolsStore((state) => state.output);
  const action = useJsonToolsStore((state) => state.action);
  const meta = useJsonToolsStore((state) => state.meta);
  const error = useJsonToolsStore((state) => state.error);
  const running = useJsonToolsStore((state) => state.running);
  const setInput = useJsonToolsStore((state) => state.setInput);
  const setAction = useJsonToolsStore((state) => state.setAction);
  const run = useJsonToolsStore((state) => state.run);

  return (
    <div className="flex h-full min-h-0 flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold">{t("jsonTools")}</h1>
        <button
          type="button"
          onClick={() => void run()}
          disabled={running}
          className="rounded border border-border px-3 py-1 text-xs text-primary hover:bg-elevated"
        >
          {t("process")}
        </button>
      </div>

      <div className="flex flex-wrap gap-1.5">
        {ACTIONS.map((value) => (
          <button
            key={value}
            type="button"
            onClick={() => setAction(value)}
            className={`rounded border px-3 py-1 text-xs ${
              action === value
                ? "border-accent bg-accent/20 text-text"
                : "border-border text-muted hover:bg-elevated"
            }`}
          >
            {t(ACTION_LABELS[value])}
          </button>
        ))}
      </div>

      <div className="grid min-h-0 flex-1 grid-cols-2 gap-3">
        <div className="flex flex-col gap-2">
          <label htmlFor="json-input" className="text-xs uppercase tracking-wider text-muted">
            {t("input")}
          </label>
          <textarea
            id="json-input"
            value={input}
            onChange={(event) => setInput(event.target.value)}
            placeholder={t("enterJson")}
            spellCheck={false}
            className="min-h-0 flex-1 resize-none rounded border border-border bg-elevated p-3 font-mono text-sm text-text outline-none focus:border-accent"
          />
        </div>
        <div className="flex flex-col gap-2">
          <label htmlFor="json-output" className="text-xs uppercase tracking-wider text-muted">
            {t("output")}
          </label>
          <textarea
            id="json-output"
            value={output}
            readOnly
            spellCheck={false}
            className="min-h-0 flex-1 resize-none rounded border border-border bg-elevated p-3 font-mono text-sm text-text outline-none"
          />
        </div>
      </div>

      {meta && <p className="text-xs text-muted">{meta}</p>}
      {error && <p className="text-xs text-error">{error.message}</p>}
    </div>
  );
}
