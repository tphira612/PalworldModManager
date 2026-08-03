export type ModFileKind = "standard_pak" | "logic_pak" | "ue4ss";

export interface InstalledMod {
  modId: number;
  fileId: number;
  name: string;
  thumbnailUrl: string | null;
  kind: ModFileKind;
  ue4ssModName?: string; // only present for ue4ss kind, used for mods.txt lookup
  enabled: boolean;
}