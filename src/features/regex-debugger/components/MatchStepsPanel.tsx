import { useTranslation } from "@/lib/i18n";
import { buildMatchSteps } from "../lib/matchSteps";
import { useRegexDebuggerStore } from "../store";

export function MatchStepsPanel() {
  const { t } = useTranslation();
  const parseResult = useRegexDebuggerStore((state) => state.parseResult);
  const parseError = useRegexDebuggerStore((state) => state.parseError);
  const testResult = useRegexDebuggerStore((state) => state.testResult);

  const steps = testResult ? buildMatchSteps(testResult) : [];

  return (
    <div className="flex flex-col gap-4 text-xs">
      <section className="flex flex-col gap-2">
        <h2 className="text-xs uppercase tracking-wider text-muted">{t("parseStats")}</h2>
        {parseResult && (
          <>
            <p className="text-text">
              {t("engine")}: {parseResult.engine}
            </p>
            <p className="text-muted">
              {t("nodeCount")}: {parseResult.nodeCount} · {t("redosSafe")}:{" "}
              {parseResult.redosSafe ? t("yes") : t("no")}
            </p>
          </>
        )}
        {parseError && (
          <p className="text-muted">
            {t("parseError")}: {parseError.code}
          </p>
        )}
        {!parseResult && !parseError && <p className="text-muted">{t("detailsPlaceholder")}</p>}
      </section>

      <section className="flex flex-col gap-2 border-t border-border pt-4">
        <h2 className="text-xs uppercase tracking-wider text-muted">{t("steps")}</h2>
        <p className="text-[11px] text-muted">{t("noBacktracking")}</p>
        {steps.length === 0 ? (
          <p className="text-muted">{t("noSteps")}</p>
        ) : (
          <ul className="flex flex-col gap-1">
            {steps.map((step) => (
              <li
                key={step.key}
                className="rounded border border-border bg-elevated px-2 py-1 font-mono text-text"
              >
                <span className={step.kind === "group" ? "text-muted" : "text-accent"}>
                  {step.label}
                </span>
                : {step.text || "∅"}
                <span className="ml-1 text-muted">
                  [{step.start}, {step.end})
                </span>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
