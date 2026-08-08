import { useEffect, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useAppState } from "../../state";
import { useToastStore } from "../../store/toastStore";
import type { InstalledMod } from "../../types";

export function useInstalledMods() {
  const gameRoot = useAppState((s) => s.gameRoot);
  const [mods, setMods] = useState<InstalledMod[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const push = useToastStore((s) => s.push);

  const refresh = useCallback(async (root: string) => {
    if (!root) return;
    setLoading(true);
    setError(null);
    try {
      const result = await invoke<InstalledMod[]>("get_installed_mods", { gameRoot: root });
      setMods(result);
    } catch (err) {
      const message = String(err);
      setError(message);
      setMods([]);
      push('error', 'Mod scan failed', message);
    } finally {
      setLoading(false);
    }
  }, [push]);

  useEffect(() => {
    if (!gameRoot) {
      setMods([]);
      return;
    }
    refresh(gameRoot);
  }, [gameRoot, refresh]);

  return { mods, loading, error, refresh };
}