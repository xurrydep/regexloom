import { describe, expect, it } from "vitest";
import { categoriesOf, filterPatterns, type LibraryEntry } from "./lib/filter";

const entries: LibraryEntry[] = [
  {
    name: "Email",
    category: "Web",
    pattern: String.raw`[\w.+-]+@[\w-]+\.[\w.-]+`,
    flags: "",
    description: "Practical email pattern",
    sampleText: "ada@example.com",
  },
  {
    name: "IPv4",
    category: "Network",
    pattern: String.raw`\d+\.\d+\.\d+\.\d+`,
    flags: "",
    description: "Dotted address",
    sampleText: "192.168.1.1",
  },
  {
    name: "Log level",
    category: "Text & Logs",
    pattern: String.raw`\b(?:INFO|ERROR)\b`,
    flags: "i",
    description: "Severity label",
    sampleText: "INFO ok",
  },
];

describe("categoriesOf", () => {
  it("returns sorted unique categories", () => {
    expect(categoriesOf(entries)).toEqual(["Network", "Text & Logs", "Web"]);
  });
});

describe("filterPatterns", () => {
  it("filters by category and case-insensitive query", () => {
    expect(filterPatterns(entries, "", "Network").map((entry) => entry.name)).toEqual(["IPv4"]);
    expect(filterPatterns(entries, "severity", "all").map((entry) => entry.name)).toEqual([
      "Log level",
    ]);
    expect(filterPatterns(entries, "IPV4", "all").map((entry) => entry.name)).toEqual(["IPv4"]);
  });

  it("returns all entries for empty query and all category", () => {
    expect(filterPatterns(entries, "  ", "all").length).toBe(3);
  });
});
