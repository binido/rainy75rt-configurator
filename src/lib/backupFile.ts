import type { BackupRestoreScope, ConfigBackup } from "./types.js";

export function detectBackupSections(backup: ConfigBackup): BackupRestoreScope {
  const r = backup.regions;
  return {
    keymap: Boolean(r.keyMap?.length || r.keyMapFn?.length),
    lighting: Boolean(
      r.keyRgb?.length ||
      r.keyRgbMode?.length ||
      r.keyRgbPublic?.length ||
      r.keyDynamic?.length ||
      r.tactileLight?.length,
    ),
    performance: Boolean(r.performance),
    advanced: Boolean(r.advanced),
  };
}

export function downloadBackupJson(
  backup: ConfigBackup,
  prefix = "rainy75rt-backup",
): void {
  const json = JSON.stringify(backup, null, 2);
  const blob = new Blob([json], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = `${prefix}-${backup.firmwareDisplay}.json`;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  URL.revokeObjectURL(url);
}

export async function readBackupFile(
  file: Pick<File, "text">,
): Promise<ConfigBackup> {
  const text = await file.text();
  return JSON.parse(text) as ConfigBackup;
}
