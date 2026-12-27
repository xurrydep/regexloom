import { useTranslation } from "@/lib/i18n";
import { buildHighlightSegments } from "../lib/highlight";
import { useRegexTesterStore } from "../store";

export function PreviewPane() {
  const { t } = useTranslation();
  const input = useRegexTesterStore((state) => state.input);
  const result = useRegexTesterStore((state) => state.result);

  const segments = buildHighlightSegments(input, result?.matches ?? []);

  return (
    <div className="flex min-h-[120px] flex-col gap-2">
      <p className="text-xs uppercase tracking-wider text-muted">{t("matches")}</p>
      <pre className="min-h-0 flex-1 overflow-auto whitespace-pre-wrap break-words rounded border border-border bg-elevated p-3 font-mono text-sm text-text">
        {input ? (
          segments.map((segment) =>
            segment.matchIndex === null ? (
              <span key={`${segment.start}-${segment.end}`}>{segment.text}</span>
            ) : (
              <mark
                key={`${segment.start}-${segment.end}-${segment.matchIndex}`}
                className="rounded bg-accent/30 text-text"
              >
                {segment.text}
              </mark>
            ),
          )
        ) : (
          <span className="text-muted">{t("placeholderInput")}</span>
        )}
      </pre>
    </div>
  );
}
