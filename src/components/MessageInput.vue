<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import { ArrowUp, KeyRound, LoaderCircle, Paperclip, RotateCw, X } from "lucide-vue-next";
import { useConversationsStore } from "../stores/conversationStore";
import { useSettingsStore } from "../stores/settingsStore";

defineEmits(["settings"]);
const chats = useConversationsStore();
const settings = useSettingsStore();
const field = ref<HTMLTextAreaElement>();
const picker = ref<HTMLInputElement>();
const canSend = computed(() => chats.canSend && !settings.isLoading && settings.isApiKeySet);

function pickImage(event: Event) {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (file) void chats.attachImage(file);
}

function resize() {
    const input = field.value;
    if (!input) return;
    input.style.height = "auto";
    input.style.height = `${input.scrollHeight}px`;
}

watch(() => chats.composer?.draft, resize, { flush: "post" });
watch(() => chats.activeConversationId, () => field.value?.focus(), { flush: "post" });

async function send() {
    if (!canSend.value) return;
    const id = chats.activeConversationId;
    await chats.sendMessage();
    await nextTick();
    if (chats.activeConversationId === id && !document.querySelector("dialog[open]")) field.value?.focus();
}

function onEnter(event: KeyboardEvent) {
    if (event.shiftKey || event.isComposing) return;
    event.preventDefault();
    void send();
}
</script>

<template>
    <form v-if="chats.composer" class="mx-auto w-full max-w-3xl px-5 pb-5" @submit.prevent="send">
        <div v-if="!settings.isApiKeySet && !settings.isLoading" class="mb-3 flex flex-wrap items-center gap-2 text-zinc-300">
            <KeyRound :size="15" />
            <span>{{ settings.error || "Necesitas una clave de OpenAI para enviar mensajes." }}</span>
            <button type="button" class="text-emerald-300 underline" @click="$emit('settings')">Configurar</button>
        </div>
        <p v-if="chats.composer.error" role="alert" class="mb-3">{{ chats.composer.error }}</p>
        <div v-if="chats.composer.image" class="relative mb-2 w-fit">
            <img :src="chats.composer.image" alt="Imagen para enviar" class="max-h-24 max-w-32 rounded-xl" />
            <button type="button" class="absolute right-1 top-1 rounded-full bg-black/75 p-1"
                aria-label="Quitar imagen" :disabled="chats.composer.sending" @click="chats.attachImage()">
                <X :size="15" />
            </button>
        </div>
        <div class="flex items-end gap-3 rounded-2xl border border-white/15 bg-[#26282c] p-3 shadow-lg focus-within:border-emerald-300/60">
            <input ref="picker" type="file" hidden accept="image/png,image/jpeg,image/webp" @change="pickImage" />
            <button type="button" class="icon-button mb-0.5" aria-label="Adjuntar imagen"
                :disabled="chats.composer.sending || chats.composer.reading" @click="picker?.click()">
                <Paperclip :size="18" />
            </button>
            <textarea ref="field" rows="1" aria-label="Mensaje" placeholder="Escribe un mensaje…"
                class="my-1.5 max-h-36 min-w-0 flex-1 resize-none px-2 leading-6 outline-none"
                :value="chats.composer.draft" :readonly="chats.composer.sending"
                @keydown.enter="onEnter" @input="chats.editDraft(($event.target as HTMLTextAreaElement).value)" />
            <button class="grid size-9 shrink-0 place-items-center rounded-xl bg-emerald-300 text-zinc-950 hover:bg-emerald-200"
                :disabled="!canSend" :aria-label="chats.composer.requestId && chats.composer.error ? 'Reintentar envío' : 'Enviar mensaje'">
                <LoaderCircle v-if="chats.composer.sending" :size="18" class="animate-spin" />
                <RotateCw v-else-if="chats.composer.requestId && chats.composer.error" :size="17" />
                <ArrowUp v-else :size="20" />
            </button>
        </div>
    </form>
</template>
