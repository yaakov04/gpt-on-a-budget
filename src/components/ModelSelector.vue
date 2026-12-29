<script setup lang="ts">
import { ChevronDown } from "lucide-vue-next";
import { useLlmStore } from "../stores/llmStore";

const models = useLlmStore();

function changeModel(event: Event) {
    const select = event.target as HTMLSelectElement;
    const id = Number(select.value);
    // Keep showing the confirmed value until the database accepts the change.
    select.value = String(models.selectedModel?.id ?? "");
    void models.selectModel(id);
}
</script>

<template>
    <label class="block text-xs text-zinc-400">
        Modelo para chats nuevos
        <span class="relative mt-2 block">
            <select class="w-full appearance-none rounded-lg border border-white/10 bg-zinc-900 py-2.5 pl-3 pr-8 text-sm text-zinc-100"
                :disabled="models.isLoading" :value="models.selectedModel?.id ?? ''" @change="changeModel">
                <option disabled value="">{{ models.isLoading ? 'Cargando…' : 'Elige un modelo' }}</option>
                <option v-for="model in models.models" :key="model.id" :value="model.id">
                    {{ model.modelName }}
                </option>
            </select>
            <ChevronDown class="pointer-events-none absolute right-3 top-3" :size="16" />
        </span>
    </label>
    <p v-if="models.error" role="alert">{{ models.error }}
        <button class="underline" @click="models.loadModels">Reintentar</button>
    </p>
</template>
