import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useAppState } from "../../state";
import type { InstalledMod } from "../../types";

export function useInstalledMods() {
  const gameRoot = useAppState((s) => s.gameRoot);
  const [mods, setMods] = useState<InstalledMod[]>([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!gameRoot) return;
    setLoading(true);
    invoke<InstalledMod[]>("get_installed_mods", { game_root: gameRoot })
      .then(setMods)
      .finally(() => setLoading(false));
  }, [gameRoot]);

  return { mods, loading };
}