export interface LibraryEntry {
  name: string;
  category: string;
  pattern: string;
  flags: string;
  description: string;
  sampleText: string;
}

export function categoriesOf(entries: readonly LibraryEntry[]): string[] {
  return [...new Set(entries.map((entry) => entry.category))].sort((a, b) => a.localeCompare(b));
}

export function filterPatterns<T extends LibraryEntry>(
  entries: readonly T[],
  query: string,
  category: string,
): T[] {
  const needle = query.trim().toLowerCase();
  return entries.filter((entry) => {
    if (category && category !== "all" && entry.category !== category) return false;
    if (!needle) return true;
    return [entry.name, entry.category, entry.pattern, entry.description]
      .join(" ")
      .toLowerCase()
      .includes(needle);
  });
}
