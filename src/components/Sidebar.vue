<script setup lang="ts">
import { KeyRound, Layers, LoaderCircle, MessageSquare, Plus, X } from "lucide-vue-next";
import ModelSelector from "./ModelSelector.vue";
import { useConversationsStore } from "../stores/conversationStore";
import { useLlmStore } from "../stores/llmStore";
import { useSettingsStore } from "../stores/settingsStore";

const emit = defineEmits(["close", "settings", "create"]);
const chats = useConversationsStore();
const models = useLlmStore();
const settings = useSettingsStore();

function select(id: number) {
    chats.selectConversation(id);
    emit("close");
}
</script>

<template>
    <aside class="flex h-full w-60 shrink-0 flex-col gap-5 border-r border-white/5 bg-[#121315] p-4">
        <div class="flex items-center gap-2 pt-1">
            <Layers :size="23" class="text-emerald-300" />
            <h1 class="font-semibold tracking-tight">GPT on a Budget</h1>
            <button class="icon-button ml-auto sm:hidden" aria-label="Cerrar menú" @click="emit('close')">
                <X :size="16" />
            </button>
        </div>
        <button class="primary" :disabled="chats.isLoading || !models.canCreate" @click="emit('create')">
            <Plus :size="17" /> Nuevo chat
        </button>
        <nav aria-label="Conversaciones" class="min-h-0 flex-1 space-y-1 overflow-y-auto">
            <h2 class="mb-3 px-2 text-xs font-medium text-zinc-400">Historial</h2>
            <p v-if="!chats.conversations.length" class="px-2 text-xs text-zinc-400">
                {{ chats.isLoading ? 'Cargando…' : 'Sin conversaciones' }}
            </p>
            <button v-for="chat in chats.conversations" :key="chat.id" :aria-current="chat.id === chats.activeConversationId"
                class="flex w-full items-center gap-2 rounded-lg px-2.5 py-2.5 text-left text-zinc-300 hover:bg-white/5 aria-current:bg-white/10 aria-current:text-white"
                @click="select(chat.id)">
                <LoaderCircle v-if="chats.composers[chat.id]?.sending" :size="15" class="shrink-0 animate-spin text-emerald-300" />
                <MessageSquare v-else :size="15" class="shrink-0 text-zinc-400" />
                <span class="truncate">{{ chat.title }}</span>
                <span v-if="chats.composers[chat.id]?.error" class="ml-auto text-xs text-rose-300">Error</span>
            </button>
        </nav>
        <ModelSelector />
        <button class="flex items-center gap-2 border-t border-white/10 px-1 pt-4 text-zinc-300 hover:text-white"
            aria-haspopup="dialog" @click="emit('settings')">
            <KeyRound :size="16" /> Clave de API
            <span v-if="settings.isApiKeySet" class="ml-auto text-xs text-emerald-300">Guardada</span>
        </button>
    </aside>
</template>
