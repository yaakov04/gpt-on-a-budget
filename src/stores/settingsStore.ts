import { defineStore } from "pinia";
import { ref } from "vue";
import * as settings from "../services/SettingsService";

export const useSettingsStore = defineStore("settings", () => {
    const isApiKeySet = ref<boolean | null>(null);
    const isLoading = ref(false);
    const error = ref("");

    async function update(operation: () => Promise<boolean>) {
        if (isLoading.value) return;
        error.value = "";
        isLoading.value = true;
        try {
            isApiKeySet.value = await operation();
        } catch {
            error.value = "No se pudo acceder al llavero. Comprueba que esté desbloqueado.";
        } finally {
            isLoading.value = false;
        }
    }

    // Pass a callback so the key never appears in Pinia state or action arguments.
    const checkApiKey = () => update(settings.hasApiKey);
    const saveApiKey = (readKey: () => string) => update(async () => {
        const key = readKey().trim();
        if (!key) throw new Error("Clave vacía");
        await settings.setApiKey(key);
        return true;
    });
    const deleteApiKey = () => update(async () => {
        await settings.deleteApiKey();
        return false;
    });

    return { isApiKeySet, isLoading, error, checkApiKey, saveApiKey, deleteApiKey };
});
