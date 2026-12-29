import { invoke } from "@tauri-apps/api/core";
import type { Commands } from "../interfaces/TauriContracts";

export function errorMessage(error: unknown, fallback: string): string {
    return typeof error === "string" ? error : fallback;
}

// SQLite i64 values outside this range cannot round-trip through JSON in a WebView.
export function safeId(id: number): number {
    if (!Number.isSafeInteger(id) || id < 1) {
        throw new RangeError("Identificador fuera del rango seguro de JavaScript");
    }
    return id;
}

export function call<K extends keyof Commands>(
    command: K,
    ...args: Commands[K][0] extends undefined ? [] : [Commands[K][0]]
): Promise<Commands[K][1]> {
    const payload = args[0];
    for (const field of ["conversationId", "modelId", "llmModelId"] as const) {
        if (payload && field in payload) {
            const id = (payload as Partial<Record<typeof field, number>>)[field];
            if (id !== undefined) safeId(id);
        }
    }
    return invoke<Commands[K][1]>(command, payload);
}
