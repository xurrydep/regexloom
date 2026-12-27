import { useTranslation } from "@/lib/i18n";
import { usePatternLibraryStore } from "../store";

export function PatternLibraryDetails() {
  const { t } = useTranslation();
  const builtins = usePatternLibraryStore((state) => state.builtins);
  const saved = usePatternLibraryStore((state) => state.saved);
  const selectedKey = usePatternLibraryStore((state) => state.selectedKey);

  const selected =
    builtins.find((pattern) => selectedKey === `builtin:${pattern.id}`) ??
    saved.find((pattern) => selectedKey === `saved:${pattern.id}`);

  if (!selected) {
    return <p className="text-sm text-muted">{t("detailsPlaceholder")}</p>;
  }

  return (
    <div className="flex flex-col gap-3 text-xs">
      <section className="flex flex-col gap-1">
        <h2 className="text-xs uppercase tracking-wider text-muted">{t("matchDetails")}</h2>
        <p className="font-semibold text-text">{selected.name}</p>
        <p className="text-muted">
          {selected.category} · {t("engine")}: {selected.engine}
        </p>
      </section>
      <section className="flex flex-col gap-1">
        <p className="text-[10px] uppercase tracking-wider text-muted">{t("pattern")}</p>
        <pre className="whitespace-pre-wrap break-all rounded border border-border bg-elevated p-2 font-mono text-text">
          {selected.pattern}
        </pre>
        <p className="text-muted">
          {t("flags")}: {selected.flags || "—"}
        </p>
      </section>
      {selected.description && <p className="text-muted">{selected.description}</p>}
      {selected.sampleText && (
        <section className="flex flex-col gap-1">
          <p className="text-[10px] uppercase tracking-wider text-muted">{t("sampleText")}</p>
          <pre className="whitespace-pre-wrap break-words rounded border border-border bg-elevated p-2 font-mono text-muted">
            {selected.sampleText}
          </pre>
        </section>
      )}
    </div>
  );
}
