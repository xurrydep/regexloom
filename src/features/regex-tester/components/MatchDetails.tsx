import { type TranslationKey, useTranslation } from "@/lib/i18n";
import type { EngineCapabilities, MatchInfo } from "@/lib/ipc/regex";
import { useRegexTesterStore } from "../store";

const MAX_VISIBLE_MATCHES = 50;

type CapabilityKey =
  "lookaround" | "backreferences" | "atomicGroups" | "conditional" | "unicode" | "redosSafe";

const CAPABILITY_LABELS: ReadonlyArray<{ key: CapabilityKey; label: TranslationKey }> = [
  { key: "unicode", label: "capUnicode" },
  { key: "redosSafe", label: "redosSafe" },
  { key: "lookaround", label: "capLookaround" },
  { key: "backreferences", label: "capBackreferences" },
  { key: "atomicGroups", label: "capAtomicGroups" },
  { key: "conditional", label: "capConditional" },
];

export function MatchDetails() {
  const { t } = useTranslation();
  const capabilities = useRegexTesterStore((state) => state.capabilities);
  const result = useRegexTesterStore((state) => state.result);
  const error = useRegexTesterStore((state) => state.error);

  const visible = result?.matches.slice(0, MAX_VISIBLE_MATCHES) ?? [];
  const hidden = (result?.matchCount ?? 0) - visible.length;

  return (
    <div className="flex flex-col gap-4 text-sm">
      <section className="flex flex-col gap-2">
        <h2 className="text-xs uppercase tracking-wider text-muted">{t("matchDetails")}</h2>
        {error && (
          <div className="rounded border border-border bg-elevated p-2 text-xs">
            <p className="font-semibold text-text">
              {t("syntaxError")}: {error.code}
            </p>
            <p className="mt-1 whitespace-pre-wrap text-muted">{error.message}</p>
            {error.feature && (
              <p className="mt-1 text-muted">
                {t("unsupported")}: {error.feature}
                {error.position !== undefined ? ` (${t("position")} ${error.position})` : ""}
              </p>
            )}
          </div>
        )}
        {result && (
          <>
            <div className="grid grid-cols-2 gap-2 text-xs">
              <Stat label={t("matches")} value={String(result.matchCount)} />
              <Stat label={t("elapsed")} value={`${result.elapsedMs} ms`} />
              <Stat
                label={t("inputSize")}
                value={`${result.inputBytes} B / ${result.inputChars}`}
              />
              <Stat label={t("lines")} value={String(result.lineCount)} />
            </div>
            {result.truncated && (
              <p className="rounded border border-border bg-elevated px-2 py-1 text-xs text-muted">
                {t("truncated")}
              </p>
            )}
            {result.matchCount === 0 && <p className="text-xs text-muted">{t("noMatches")}</p>}
            <ul className="flex flex-col gap-2">
              {visible.map((match) => (
                <MatchItem key={match.index} match={match} />
              ))}
            </ul>
            {hidden > 0 && (
              <p className="text-xs text-muted">
                {t("showing")} {visible.length} / {result.matchCount}
              </p>
            )}
          </>
        )}
      </section>

      {capabilities && <CapabilityPanel capabilities={capabilities} />}
    </div>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded border border-border bg-elevated p-2">
      <p className="text-[10px] uppercase tracking-wider text-muted">{label}</p>
      <p className="mt-0.5 font-mono text-text">{value}</p>
    </div>
  );
}

function MatchItem({ match }: { match: MatchInfo }) {
  const { t } = useTranslation();
  return (
    <li className="rounded border border-border bg-elevated p-2 text-xs">
      <p className="font-mono text-text">
        #{match.index} · {match.span.text || "∅"}
      </p>
      <p className="mt-0.5 text-muted">
        {match.line}:{match.column} · [{match.span.start}, {match.span.end})
      </p>
      {match.groups.length > 0 && (
        <ul className="mt-2 flex flex-col gap-1 border-t border-border pt-2">
          {match.groups.map((group) => (
            <li key={group.index} className="font-mono text-muted">
              {group.name
                ? `${t("groupLabel")} ${group.index} (${group.name})`
                : `${t("groupLabel")} ${group.index}`}
              : {group.span ? group.span.text || "∅" : t("notMatched")}
            </li>
          ))}
        </ul>
      )}
    </li>
  );
}

function CapabilityPanel({ capabilities }: { capabilities: EngineCapabilities }) {
  const { t } = useTranslation();
  return (
    <section className="flex flex-col gap-2 border-t border-border pt-4">
      <h2 className="text-xs uppercase tracking-wider text-muted">{t("capabilities")}</h2>
      <p className="text-xs text-text">
        {t("engine")}: {capabilities.name} ({capabilities.id})
      </p>
      <ul className="flex flex-col gap-1 text-xs">
        {CAPABILITY_LABELS.map(({ key, label }) => (
          <li key={key} className="flex items-center justify-between text-muted">
            <span>{t(label)}</span>
            <span className={capabilities[key] ? "text-text" : "text-muted"}>
              {capabilities[key] ? t("yes") : t("no")}
            </span>
          </li>
        ))}
      </ul>
      <p className="text-[11px] text-muted">
        {t("limits")}: {capabilities.maxPatternLen} B · {capabilities.maxInputBytes} B ·{" "}
        {capabilities.timeoutMs} ms · {capabilities.supportedFlags.join(" ")}
      </p>
      {CAPABILITY_LABELS.filter(({ key }) => !capabilities[key]).map(({ label }) => (
        <p key={label} className="text-[11px] text-muted">
          {t(label)} — {t("unsupported")}
        </p>
      ))}
    </section>
  );
}
