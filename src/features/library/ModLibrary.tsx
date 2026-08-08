import { useInstalledMods } from "./useInstalledMods";
import { ModCard } from "./ModCard";

export function ModLibrary() {
  const { mods, loading, error } = useInstalledMods();

  if (loading) return <p className="control-description">Scanning mods folder...</p>;
  if (error) return <p className="form-error">Scan failed: {error}</p>;
  if (mods.length === 0) return <p className="control-description">No mods installed yet.</p>;

  return (
    <div style={{ display: "flex", flexWrap: "wrap", gap: 12 }}>
      {mods.map((mod) => (
        <ModCard key={`${mod.kind}-${mod.modId || mod.name}-${mod.fileId || 0}`} mod={mod} />
      ))}
    </div>
  );
}