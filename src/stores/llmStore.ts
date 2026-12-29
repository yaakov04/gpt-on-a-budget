import { defineStore } from "pinia";
import { computed, ref } from "vue";
import * as llm from "../services/LlmService";
import { errorMessage } from "../services/tauri";

export const useLlmStore = defineStore("models", () => {
    const models = ref<llm.Model[]>([]);
    const selectedModel = computed(() => models.value.find(model => model.isDefault));
    const isLoading = ref(false);
    const canCreate = computed(() => !!selectedModel.value && !isLoading.value);
    const error = ref("");

    async function loadModels() {
        if (isLoading.value) return;
        error.value = "";
        isLoading.value = true;
        try {
            // The list includes is_default, even if an older database has no default.
            models.value = await llm.getAvailableModels();
        } catch (cause) {
            error.value = errorMessage(cause, "No se pudieron cargar los modelos.");
        } finally {
            isLoading.value = false;
        }
    }

    async function selectModel(id: number) {
        if (isLoading.value || !models.value.some(model => model.id === id)) return;
        isLoading.value = true;
        error.value = "";
        try {
            await llm.setDefaultModel(id);
            for (const model of models.value) model.isDefault = model.id === id;
        } catch (cause) {
            error.value = errorMessage(cause, "No se pudo cambiar el modelo.");
        } finally {
            isLoading.value = false;
        }
    }

    return { models, selectedModel, canCreate, isLoading, error, loadModels, selectModel };
});
