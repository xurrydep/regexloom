import { invoke } from "@tauri-apps/api/core";

export interface AppInfo {
  version: string;
  offline: true;
  modules: readonly string[];
}

/** Thin, typed bridge to Rust commands. No business logic lives here. */
export function getAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}
