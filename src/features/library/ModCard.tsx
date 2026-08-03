import type { InstalledMod } from "../../types";

export function ModCard({ mod }: { mod: InstalledMod }) {
  return (
    <div style={{ border: "1px solid #333", borderRadius: 8, overflow: "hidden", width: 200 }}>
      <img
        src={mod.thumbnailUrl ?? "/placeholder-mod.png"}
        alt={mod.name}
        style={{ width: "100%", height: 120, objectFit: "cover" }}
      />
      <div style={{ padding: 8 }}>
        <p style={{ fontWeight: 600, margin: 0 }}>{mod.name}</p>
        <span style={{ color: mod.enabled ? "limegreen" : "gray" }}>
          {mod.enabled ? "Enabled" : "Disabled"}
        </span>
      </div>
    </div>
  );
}