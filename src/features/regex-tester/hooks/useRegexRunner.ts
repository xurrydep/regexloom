import { useEffect } from "react";
import { getRegexCapabilities, normalizeIpcError, testRegex } from "@/lib/ipc/regex";
import { useRegexTesterStore } from "../store";

const DEBOUNCE_MS = 150;

export function useRegexRunner(): void {
  const pattern = useRegexTesterStore((state) => state.pattern);
  const flags = useRegexTesterStore((state) => state.flags);
  const input = useRegexTesterStore((state) => state.input);
  const setCapabilities = useRegexTesterStore((state) => state.setCapabilities);
  const setResult = useRegexTesterStore((state) => state.setResult);
  const setError = useRegexTesterStore((state) => state.setError);
  const setRunning = useRegexTesterStore((state) => state.setRunning);

  useEffect(() => {
    let active = true;
    getRegexCapabilities()
      .then((capabilities) => {
        if (active) setCapabilities(capabilities);
      })
      .catch((error: unknown) => {
        if (active) setError(normalizeIpcError(error));
      });
    return () => {
      active = false;
    };
  }, [setCapabilities, setError]);

  useEffect(() => {
    if (!pattern) {
      setResult(null);
      setError(null);
      setRunning(false);
      return;
    }

    let cancelled = false;
    const timer = setTimeout(() => {
      setRunning(true);
      testRegex({ pattern, flags, input })
        .then((result) => {
          if (cancelled) return;
          setResult(result);
          setError(null);
          setRunning(false);
        })
        .catch((error: unknown) => {
          if (cancelled) return;
          setResult(null);
          setError(normalizeIpcError(error));
          setRunning(false);
        });
    }, DEBOUNCE_MS);

    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [pattern, flags, input, setResult, setError, setRunning]);
}
