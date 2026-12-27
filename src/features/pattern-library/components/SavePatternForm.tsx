import { useState, type FormEvent } from "react";
import { useTranslation } from "@/lib/i18n";
import type { SavePatternRequest } from "@/lib/ipc/library";

const EMPTY: SavePatternRequest = {
  name: "",
  category: "",
  pattern: "",
  flags: "",
  sampleText: "",
  description: "",
};

interface Props {
  onCreate: (request: SavePatternRequest) => Promise<boolean>;
}

export function SavePatternForm({ onCreate }: Props) {
  const { t } = useTranslation();
  const [form, setForm] = useState<SavePatternRequest>(EMPTY);
  const [saving, setSaving] = useState(false);

  const update = (field: keyof SavePatternRequest, value: string) => {
    setForm((current) => ({ ...current, [field]: value }));
  };

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setSaving(true);
    const ok = await onCreate(form);
    setSaving(false);
    if (ok) setForm(EMPTY);
  };

  return (
    <form
      onSubmit={submit}
      className="flex flex-col gap-2 rounded border border-border bg-elevated p-3 text-xs"
    >
      <h2 className="text-xs uppercase tracking-wider text-muted">{t("saveForm")}</h2>
      <div className="grid grid-cols-2 gap-2">
        <input
          aria-label={t("name")}
          value={form.name}
          onChange={(event) => update("name", event.target.value)}
          placeholder={t("name")}
          className="rounded border border-border bg-surface px-2 py-1 text-text outline-none focus:border-accent"
        />
        <input
          aria-label={t("category")}
          value={form.category}
          onChange={(event) => update("category", event.target.value)}
          placeholder={t("category")}
          className="rounded border border-border bg-surface px-2 py-1 text-text outline-none focus:border-accent"
        />
      </div>
      <input
        aria-label={t("pattern")}
        value={form.pattern}
        onChange={(event) => update("pattern", event.target.value)}
        placeholder={t("placeholderPattern")}
        spellCheck={false}
        className="rounded border border-border bg-surface px-2 py-1 font-mono text-text outline-none focus:border-accent"
      />
      <div className="grid grid-cols-3 gap-2">
        <input
          aria-label={t("flags")}
          value={form.flags}
          onChange={(event) => update("flags", event.target.value)}
          placeholder={t("flags")}
          spellCheck={false}
          className="rounded border border-border bg-surface px-2 py-1 font-mono text-text outline-none focus:border-accent"
        />
        <input
          aria-label={t("description")}
          value={form.description}
          onChange={(event) => update("description", event.target.value)}
          placeholder={t("description")}
          className="col-span-2 rounded border border-border bg-surface px-2 py-1 text-text outline-none focus:border-accent"
        />
      </div>
      <input
        aria-label={t("sampleText")}
        value={form.sampleText}
        onChange={(event) => update("sampleText", event.target.value)}
        placeholder={t("sampleText")}
        spellCheck={false}
        className="rounded border border-border bg-surface px-2 py-1 font-mono text-text outline-none focus:border-accent"
      />
      <div className="flex justify-end">
        <button
          type="submit"
          disabled={saving}
          className="rounded border border-accent px-3 py-1 text-text hover:bg-accent/20 disabled:opacity-50"
        >
          {t("savePattern")}
        </button>
      </div>
    </form>
  );
}
