import i18next from "i18next";
import { initReactI18next, useTranslation as useI18nTranslation } from "react-i18next";

export const en = {
  modules: "Modules",
  workspace: "Workspace",
  details: "Details",
  detailsPlaceholder: "Match details, capture groups and statistics will appear here.",
  phase0Notice:
    "Phase 0/1: architecture and base shell. Tool modules are planned and will be added one by one with tests.",
  planned: "Planned",
  themeDark: "Dark",
  themeLight: "Light",
  regexTester: "Regex Tester",
  regexDebugger: "Regex Debugger",
  textDiff: "Text Diff",
  jsonTools: "JSON Tools",
  xmlTools: "XML Tools",
  logAnalyzer: "Log Analyzer",
  batchReplace: "Batch Replace",
  textTools: "Text Tools",
  patternLibrary: "Pattern Library",
  history: "History",
  settings: "Settings",
} as const;

export type TranslationKey = keyof typeof en;

const tr: Record<TranslationKey, string> = {
  modules: "Modüller",
  workspace: "Çalışma Alanı",
  details: "Detaylar",
  detailsPlaceholder: "Eşleşme detayları, yakalama grupları ve istatistikler burada görünecek.",
  phase0Notice:
    "Faz 0/1: mimari ve temel kabuk. Araç modülleri planlandı ve testlerle birer birer eklenecek.",
  planned: "Planlandı",
  themeDark: "Koyu",
  themeLight: "Açık",
  regexTester: "Regex Test",
  regexDebugger: "Regex Hata Ayıklama",
  textDiff: "Metin Karşılaştırma",
  jsonTools: "JSON Araçları",
  xmlTools: "XML Araçları",
  logAnalyzer: "Log Analiz",
  batchReplace: "Toplu Değiştirme",
  textTools: "Metin Araçları",
  patternLibrary: "Desen Kütüphanesi",
  history: "Geçmiş",
  settings: "Ayarlar",
};

void i18next.use(initReactI18next).init({
  resources: { en: { translation: en }, tr: { translation: tr } },
  lng: "en",
  fallbackLng: "en",
  interpolation: { escapeValue: false },
});

export function setLanguage(language: "en" | "tr"): Promise<unknown> {
  return i18next.changeLanguage(language);
}

export function useTranslation() {
  const { t, i18n } = useI18nTranslation();
  return {
    t: (key: TranslationKey) => t(key),
    language: i18n.language === "tr" ? ("tr" as const) : ("en" as const),
    setLanguage,
  };
}
