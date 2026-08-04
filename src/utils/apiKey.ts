import { Store } from "@tauri-apps/plugin-store";

let store: Store | null = null;

async function getStore() {
  if (!store) store = await Store.load("settings.json");
  return store;
}

export async function saveApiKey(key: string) {
  const s = await getStore();
  await s.set("nexusApiKey", key);
  await s.save();
}

export async function getApiKey(): Promise<string | null> {
  const s = await getStore();
  return (await s.get<string>("nexusApiKey")) ?? null;
}

export async function clearApiKey() {
  const s = await getStore();
  await s.set("nexusApiKey", null);
  await s.save();
}