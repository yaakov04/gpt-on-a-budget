<script setup lang="ts">
import { ref } from "vue";
import { KeyRound, X } from "lucide-vue-next";
import { useSettingsStore } from "../stores/settingsStore";

const settings = useSettingsStore();
const modal = ref<HTMLDialogElement>();
const field = ref<HTMLInputElement>();
const confirming = ref(false);

function reset() {
    if (field.value) field.value.value = "";
    confirming.value = false;
}

async function save() {
    const input = field.value;
    if (!input?.value.trim() || settings.isLoading) return;
    const saving = settings.saveApiKey(() => input.value);
    input.value = "";
    await saving;
    if (!settings.error) modal.value?.close();
}

async function remove() {
    reset();
    await settings.deleteApiKey();
    if (!settings.error) modal.value?.close();
}

defineExpose({ open: () => modal.value?.showModal() });
</script>

<template>
    <dialog ref="modal" aria-labelledby="key-title" @close="reset">
        <div class="mb-3 flex items-center gap-3">
            <KeyRound :size="20" class="text-emerald-300" />
            <h2 id="key-title" class="text-base font-semibold">Clave de API de OpenAI</h2>
            <button class="icon-button ml-auto" aria-label="Cerrar" @click="modal?.close()"><X :size="18" /></button>
        </div>
        <p class="mb-5 text-zinc-400">La clave se guarda en el llavero de este dispositivo. No se muestra de nuevo.</p>
        <p v-if="settings.error" class="mb-4" role="alert">{{ settings.error }}
            <button class="underline" :disabled="settings.isLoading" @click="settings.checkApiKey">Reintentar</button>
        </p>
        <div v-if="confirming">
            <p>¿Eliminar la clave del llavero? Tus conversaciones se conservarán.</p>
            <div class="mt-5 flex justify-end gap-5">
                <button @click="confirming = false">Cancelar</button>
                <button class="text-rose-300" @click="remove">Confirmar eliminación</button>
            </div>
        </div>
        <form v-else @submit.prevent="save">
            <input ref="field" type="password" autocomplete="off" required pattern=".*\S.*" autofocus
                :disabled="settings.isLoading" aria-label="Clave de API de OpenAI"
                :placeholder="settings.isApiKeySet ? 'Nueva clave de API' : 'Pega tu clave de API'"
                class="w-full rounded-lg border border-white/15 bg-zinc-950 p-3" />
            <div class="mt-5 flex items-center justify-between gap-3">
                <button v-if="settings.isApiKeySet" type="button" :disabled="settings.isLoading"
                    class="text-rose-300" @click="confirming = true">Eliminar clave</button>
                <button class="primary ml-auto" :disabled="settings.isLoading">
                    {{ settings.isApiKeySet ? "Reemplazar clave" : "Guardar clave" }}
                </button>
            </div>
        </form>
    </dialog>
</template>
