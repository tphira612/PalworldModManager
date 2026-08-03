import { useInstalledMods } from "./useInstalledMods";
import { ModCard } from "./ModCard";

export function ModLibrary() {
  const { mods, loading } = useInstalledMods();

  if (loading) return <p>Loading mods...</p>;
  if (mods.length === 0) return <p>No mods installed yet.</p>;

  return (
    <div style={{ display: "flex", flexWrap: "wrap", gap: 12 }}>
      {mods.map((mod) => (
        <ModCard key={`${mod.modId}-${mod.fileId}`} mod={mod} />
      ))}
    </div>
  );
}