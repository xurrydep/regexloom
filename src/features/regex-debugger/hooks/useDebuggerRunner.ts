import { useEffect } from "react";
import { parseRegex } from "@/lib/ipc/debugger";
import { normalizeIpcError, testRegex } from "@/lib/ipc/regex";
import { useRegexDebuggerStore } from "../store";

const DEBOUNCE_MS = 180;

export function useDebuggerRunner(): void {
  const pattern = useRegexDebuggerStore((state) => state.pattern);
  const flags = useRegexDebuggerStore((state) => state.flags);
  const input = useRegexDebuggerStore((state) => state.input);
  const setParseResult = useRegexDebuggerStore((state) => state.setParseResult);
  const setParseError = useRegexDebuggerStore((state) => state.setParseError);
  const setTestResult = useRegexDebuggerStore((state) => state.setTestResult);
  const setRunning = useRegexDebuggerStore((state) => state.setRunning);

  useEffect(() => {
    if (!pattern) {
      setParseResult(null);
      setParseError(null);
      setTestResult(null);
      setRunning(false);
      return;
    }

    let cancelled = false;
    const timer = setTimeout(() => {
      setRunning(true);
      Promise.all([parseRegex({ pattern, flags }), testRegex({ pattern, flags, input })])
        .then(([parsed, tested]) => {
          if (cancelled) return;
          setParseResult(parsed);
          setParseError(null);
          setTestResult(tested);
          setRunning(false);
        })
        .catch((error: unknown) => {
          if (cancelled) return;
          setParseResult(null);
          setTestResult(null);
          setParseError(normalizeIpcError(error));
          setRunning(false);
        });
    }, DEBOUNCE_MS);

    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [pattern, flags, input, setParseResult, setParseError, setTestResult, setRunning]);
}
