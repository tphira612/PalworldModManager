import type { InstalledMod, ModFileKind } from "../../types";

const KIND_LABELS: Record<ModFileKind, string> = {
  standard_pak: 'Pak Mod',
  logic_pak: 'Blueprint Mod',
  ue4ss: 'UE4SS Lua Mod',
  palschema: 'PalSchema Mod',
};

export function ModCard({ mod }: { mod: InstalledMod }) {
  return (
    <div style={{ border: "1px solid #333", borderRadius: 8, overflow: "hidden", width: 220 }}>
      <img
        src={mod.thumbnailUrl ?? "/placeholder-mod.png"}
        alt={mod.name}
        style={{ width: "100%", height: 120, objectFit: "cover" }}
      />
      <div style={{ padding: 8 }}>
        <p style={{ fontWeight: 600, margin: 0 }}>{mod.name}</p>

        <div style={{ display: 'flex', gap: 6, marginTop: 4, flexWrap: 'wrap' }}>
          <span className="status-pill ready">{KIND_LABELS[mod.kind]}</span>
          {!mod.managed && (
            <span className="status-pill pending" title="Installed outside this app">
              Unmanaged
            </span>
          )}
        </div>

        {mod.description && (
          <p style={{ fontSize: 12, color: '#cbd5e1', margin: '6px 0 0', lineHeight: 1.4 }}>
            {mod.description.length > 120 ? `${mod.description.slice(0, 120)}...` : mod.description}
          </p>
        )}

        <p style={{ margin: '6px 0 0', fontSize: 12 }}>
          <span style={{ color: mod.enabled ? "limegreen" : "gray" }}>
            {mod.enabled ? "Enabled" : "Disabled"}
          </span>
        </p>
      </div>
    </div>
  );
}