import { open } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";

export async function selectGameRoot(): Promise<string | null> {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "Select your Palworld install folder",
    });

    if (!selected || Array.isArray(selected)) return null;

    const isValid = await invoke<boolean>("validate_game_root", { path: selected });
    if (!isValid) {
      throw new Error("This doesn't look like a valid Palworld install directory.");
    }

    return selected;
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    if (message.includes("not allowed") || message.includes("permission")) {
      throw new Error("Folder selection needs desktop permissions. Please restart the app and try again.");
    }
    throw err;
  }
}