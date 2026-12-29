<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { Layers, Menu, Plus, Trash2 } from "lucide-vue-next";
import Message from "./Message.vue";
import MessageInput from "./MessageInput.vue";
import { useConversationsStore } from "../stores/conversationStore";
import { useLlmStore } from "../stores/llmStore";
import { useSettingsStore } from "../stores/settingsStore";

defineEmits(["settings", "create", "menu"]);
const chats = useConversationsStore();
const models = useLlmStore();
const settings = useSettingsStore();
const history = ref<HTMLElement>();
const deleteDialog = ref<HTMLDialogElement>();
const activeModel = computed(() => models.models.find(model => model.id === chats.activeConversation?.llmModelId));

watch([() => chats.activeConversationId, () => chats.activeConversation?.messages.length, () => chats.composer?.sending],
    () => {
        if (history.value) history.value.scrollTop = history.value.scrollHeight;
    }, { flush: "post" });
</script>

<template>
    <main class="flex min-w-0 flex-1 flex-col">
        <header class="flex min-h-16 items-center gap-3 border-b border-white/5 px-5">
            <button class="icon-button sm:hidden" aria-label="Abrir menú" @click="$emit('menu')"><Menu :size="19" /></button>
            <h2 class="truncate font-medium">{{ chats.activeConversation?.title ?? 'Conversaciones' }}</h2>
            <span v-if="activeModel" class="truncate rounded-md bg-white/5 px-2 py-1 text-xs text-zinc-300">{{ activeModel.modelName }}</span>
            <button v-if="chats.activeConversation" class="icon-button ml-auto" aria-label="Eliminar conversación"
                :disabled="chats.composer?.sending || chats.isLoading" @click="deleteDialog?.showModal()">
                <Trash2 :size="16" />
            </button>
        </header>
        <p v-if="chats.error" role="alert" class="px-5 pt-4">{{ chats.error }}
            <button class="underline" :disabled="chats.hasPending" @click="chats.getAllConversations">Recargar</button>
        </p>
        <section ref="history" aria-label="Mensajes" aria-live="polite" class="min-h-0 flex-1 overflow-y-auto">
            <div v-if="!chats.activeConversation?.messages.length && !chats.composer?.sending"
                class="flex min-h-full flex-col items-center justify-center gap-5 p-6 text-center">
                <div class="grid size-14 place-items-center rounded-2xl border border-emerald-300/20 bg-emerald-300/10 text-emerald-300">
                    <Layers :size="28" />
                </div>
                <h3 class="text-2xl font-semibold tracking-tight">
                    {{ chats.isLoading ? "Cargando…" : chats.activeConversation ? "¿Qué tienes en mente?" : "Inicia una conversación" }}
                </h3>
                <template v-if="!chats.activeConversation && !chats.isLoading">
                    <button v-if="!settings.isApiKeySet" class="primary" :disabled="settings.isLoading" @click="$emit('settings')">
                        Configurar clave de OpenAI
                    </button>
                    <button v-else class="primary" :disabled="!models.canCreate" @click="$emit('create')">
                        <Plus :size="17" /> Nuevo chat
                    </button>
                    <p v-if="settings.error" role="alert">{{ settings.error }}</p>
                </template>
            </div>
            <div v-else class="mx-auto max-w-3xl space-y-6 px-6 py-7">
                <Message v-for="message in chats.activeConversation?.messages" :key="message.id" :message="message" />
                <p v-if="chats.composer?.sending" role="status" class="text-zinc-400">Esperando respuesta…</p>
            </div>
        </section>
        <MessageInput @settings="$emit('settings')" />
        <dialog ref="deleteDialog" aria-labelledby="delete-title">
            <form v-if="chats.activeConversation" method="dialog">
                <h3 id="delete-title" class="text-base font-semibold">¿Eliminar «{{ chats.activeConversation.title }}»?</h3>
                <p class="mt-2 text-zinc-400">Se eliminarán todos sus mensajes. Esta acción es permanente.</p>
                <div class="mt-6 flex justify-end gap-5">
                    <button autofocus>Cancelar</button>
                    <button class="text-rose-300" @click="chats.deleteConversation(chats.activeConversation.id)">Eliminar</button>
                </div>
            </form>
        </dialog>
    </main>
</template>
