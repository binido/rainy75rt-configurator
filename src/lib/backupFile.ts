import type { ConfigBackup } from "./types.js";

export function downloadBackupJson(backup: ConfigBackup): void {
  const json = JSON.stringify(backup, null, 2);
  const blob = new Blob([json], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = `rainy75rt-backup-${backup.firmwareDisplay}.json`;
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
