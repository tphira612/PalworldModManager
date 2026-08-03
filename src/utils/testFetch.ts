import { invoke } from "@tauri-apps/api/core";
import { getApiKey } from "./apiKey";

export async function testFetch(modId: number) {
  const apiKey = await getApiKey();
  if (!apiKey) throw new Error("No API key set");
  const info = await invoke("fetch_mod_info", { apiKey, modId });
  console.log(info);
}