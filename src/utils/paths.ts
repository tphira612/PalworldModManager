import { open } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";

export async function selectGameRoot(): Promise<string | null> {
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
}