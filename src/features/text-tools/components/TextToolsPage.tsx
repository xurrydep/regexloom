import { type TranslationKey, useTranslation } from "@/lib/i18n";
import type { TextAction } from "@/lib/ipc/text";
import { useTextToolsStore } from "../store";

const ACTION_LABELS: Record<TextAction, TranslationKey> = {
  base64Encode: "base64Encode",
  base64Decode: "base64Decode",
  urlEncode: "urlEncode",
  urlDecode: "urlDecode",
  htmlEncode: "htmlEncode",
  htmlDecode: "htmlDecode",
  sha256: "sha256",
  upperCase: "upperCase",
  lowerCase: "lowerCase",
  trimLines: "trimLines",
  collapseWhitespace: "collapseWhitespace",
  removeEmptyLines: "removeEmptyLines",
  sortLinesAsc: "sortLinesAsc",
  sortLinesDesc: "sortLinesDesc",
  dedupeLines: "dedupeLines",
  toLf: "toLf",
  toCrLf: "toCrLf",
};

const ACTIONS = Object.keys(ACTION_LABELS) as TextAction[];

export function TextToolsPage() {
  const { t } = useTranslation();
  const input = useTextToolsStore((state) => state.input);
  const output = useTextToolsStore((state) => state.output);
  const action = useTextToolsStore((state) => state.action);
  const stats = useTextToolsStore((state) => state.stats);
  const error = useTextToolsStore((state) => state.error);
  const running = useTextToolsStore((state) => state.running);
  const setInput = useTextToolsStore((state) => state.setInput);
  const setAction = useTextToolsStore((state) => state.setAction);
  const run = useTextToolsStore((state) => state.run);

  return (
    <div className="flex h-full min-h-0 flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold">{t("textTools")}</h1>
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
            className={`rounded border px-2 py-0.5 text-xs ${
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
          <label htmlFor="text-tools-input" className="text-xs uppercase tracking-wider text-muted">
            {t("input")}
          </label>
          <textarea
            id="text-tools-input"
            value={input}
            onChange={(event) => setInput(event.target.value)}
            placeholder={t("enterText")}
            spellCheck={false}
            className="min-h-0 flex-1 resize-none rounded border border-border bg-elevated p-3 font-mono text-sm text-text outline-none focus:border-accent"
          />
        </div>
        <div className="flex flex-col gap-2">
          <label
            htmlFor="text-tools-output"
            className="text-xs uppercase tracking-wider text-muted"
          >
            {t("output")}
          </label>
          <textarea
            id="text-tools-output"
            value={output}
            readOnly
            spellCheck={false}
            className="min-h-0 flex-1 resize-none rounded border border-border bg-elevated p-3 font-mono text-sm text-text outline-none"
          />
        </div>
      </div>

      <p className="text-xs text-muted">
        {t("stats", {
          bytes: stats.bytes,
          chars: stats.chars,
          words: stats.words,
          lines: stats.lines,
        })}
      </p>
      {error && <p className="text-xs text-error">{error.message}</p>}
    </div>
  );
}
