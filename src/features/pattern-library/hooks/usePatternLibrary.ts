import { useCallback, useEffect } from "react";
import {
  deletePattern,
  listBuiltinPatterns,
  listSavedPatterns,
  savePattern,
  type SavePatternRequest,
} from "@/lib/ipc/library";
import { normalizeIpcError } from "@/lib/ipc/regex";
import { usePatternLibraryStore } from "../store";

export function usePatternLibrary() {
  const setBuiltins = usePatternLibraryStore((state) => state.setBuiltins);
  const setSaved = usePatternLibraryStore((state) => state.setSaved);
  const setError = usePatternLibraryStore((state) => state.setError);
  const setLoading = usePatternLibraryStore((state) => state.setLoading);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const [builtins, saved] = await Promise.all([
        listBuiltinPatterns(),
        listSavedPatterns(),
      ]);
      setBuiltins(builtins);
      setSaved(saved);
      setError(null);
    } catch (error) {
      setError(normalizeIpcError(error));
    } finally {
      setLoading(false);
    }
  }, [setBuiltins, setSaved, setError, setLoading]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const createPattern = useCallback(
    async (request: SavePatternRequest): Promise<boolean> => {
      try {
        await savePattern(request);
        await refresh();
        setError(null);
        return true;
      } catch (error) {
        setError(normalizeIpcError(error));
        return false;
      }
    },
    [refresh, setError],
  );

  const removePattern = useCallback(
    async (id: number): Promise<void> => {
      try {
        await deletePattern(id);
        await refresh();
        setError(null);
      } catch (error) {
        setError(normalizeIpcError(error));
      }
    },
    [refresh, setError],
  );

  return { refresh, createPattern, removePattern };
}
