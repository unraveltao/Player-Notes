export interface Health {
  ok: boolean;
  app: string;
  component: string;
  version: string;
  sqlite: string;
}

export function isTauriRuntime(scope: unknown): boolean {
  return typeof scope === "object" && scope !== null && "__TAURI_INTERNALS__" in scope;
}

export function isHealth(value: unknown): value is Health {
  if (typeof value !== "object" || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.ok === "boolean" &&
    typeof candidate.app === "string" &&
    typeof candidate.component === "string" &&
    typeof candidate.version === "string" &&
    typeof candidate.sqlite === "string"
  );
}
