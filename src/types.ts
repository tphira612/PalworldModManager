export type ModFileKind = "standard_pak" | "logic_pak" | "ue4ss" | "palschema";

export interface InstalledMod {
  modId: number;
  fileId: number;
  name: string;
  thumbnailUrl?: string;
  kind: ModFileKind;
  description?: string;
  ue4ssModName?: string;
  enabled: boolean;
  path: string;
  managed: boolean;
}