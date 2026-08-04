import { invoke } from "@tauri-apps/api/core";
import { getApiKey } from "./apiKey";
import { useToastStore } from "../store/toastStore";

export async function testFetch(modId: number) {
  const apiKey = await getApiKey();
  if (!apiKey) throw new Error("No API key set");

  const toastStore = useToastStore.getState();
  toastStore.push("loading", "Testing Nexus API", "Checking your connection to Nexus Mods...");

  try {
    const info = await invoke("fetch_mod_info", { apiKey, modId });
    console.log(info);
    toastStore.push("success", "Nexus API OK", "The connection test completed successfully.");
  } catch (err) {
    toastStore.push("error", "Nexus API test failed", err instanceof Error ? err.message : String(err));
    throw err;
  }
}