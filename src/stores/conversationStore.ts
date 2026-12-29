import { defineStore } from "pinia";
import { computed, ref } from "vue";
import type { IConversation } from "../interfaces/ConversationInterface";
import type { MessageContent } from "../interfaces/TauriContracts";
import { readAttachment } from "../services/messageContent";
import * as conversationsApi from "../services/ConversationService";
import * as chat from "../services/ChatService";
import { errorMessage } from "../services/tauri";

interface Composer {
    draft: string;
    image?: string;
    reading?: boolean;
    requestId?: string;
    sending: boolean;
    error: string;
}

export const useConversationsStore = defineStore("conversations", () => {
    const conversations = ref<IConversation[]>([]);
    const activeConversationId = ref<number | null>(null);
    const composers = ref<Record<number, Composer>>({});
    const isLoading = ref(false);
    const error = ref("");
    const activeConversation = computed(() =>
        conversations.value.find(row => row.id === activeConversationId.value) ?? null
    );
    const composer = computed(() => activeConversation.value
        ? composers.value[activeConversation.value.id] : undefined);
    const hasPending = computed(() => Object.values(composers.value).some(item => item.sending));
    const canSend = computed(() => {
        const current = composer.value;
        return !!current && !current.reading && !current.sending && !isLoading.value &&
            !!(current.draft.trim() || current.image);
    });

    function selectConversation(id: number) {
        if (!conversations.value.some(row => row.id === id)) return;
        composers.value[id] ??= { draft: "", sending: false, error: "" };
        activeConversationId.value = id;
    }

    async function updateList(operation: () => Promise<void>) {
        if (isLoading.value) return;
        isLoading.value = true;
        error.value = "";
        try {
            await operation();
        } catch (cause) {
            error.value = errorMessage(cause, "No se pudo actualizar el historial.");
        } finally {
            isLoading.value = false;
        }
    }

    async function getAllConversations() {
        if (hasPending.value) return;
        await updateList(async () => {
            conversations.value = await conversationsApi.getAll();
            const selected = activeConversation.value ?? conversations.value[0];
            if (selected) selectConversation(selected.id);
            else activeConversationId.value = null;
        });
    }

    async function createConversation(llmModelId?: number) {
        await updateList(async () => {
            const titles = new Set(conversations.value.map(row => row.title));
            let n = conversations.value.length + 1;
            while (titles.has(`Chat ${n}`)) n++;
            const title = `Chat ${n}`;
            const created = await conversationsApi.create(title, llmModelId);
            conversations.value.unshift(created);
            selectConversation(created.id);
        });
    }

    async function deleteConversation(id: number) {
        if (composers.value[id]?.sending) return;
        await updateList(async () => {
            const deleted = await conversationsApi.deleteById(id);
            conversations.value = conversations.value.filter(row => row.id !== deleted);
            delete composers.value[deleted];
            if (activeConversationId.value === deleted) {
                activeConversationId.value = null;
                if (conversations.value.length) selectConversation(conversations.value[0].id);
            }
        });
    }

    function editDraft(text: string) {
        const current = composer.value;
        if (!current || current.sending || current.draft === text) return;
        current.draft = text;
        current.requestId = undefined;
        current.error = "";
    }

    async function attachImage(file?: File) {
        const current = composer.value;
        if (!current || current.sending || current.reading) return;
        current.error = "";
        current.reading = true;
        try {
            current.image = file ? await readAttachment(file) : undefined;
            current.requestId = undefined;
        } catch (cause) {
            current.error = cause instanceof Error ? cause.message : "No se pudo adjuntar la imagen.";
        } finally {
            current.reading = false;
        }
    }

    async function sendMessage() {
        // Capture both objects before awaiting: the user may switch chats.
        const target = activeConversation.value;
        const current = composer.value;
        if (!target || !current || !canSend.value) return;
        current.sending = true;
        current.error = "";
        try {
            current.requestId ??= crypto.randomUUID();
            let content: MessageContent = current.draft;
            if (current.image) {
                content = [];
                if (current.draft.trim()) content.push({ type: "text", text: current.draft });
                content.push({ type: "image_url", image_url: { url: current.image } });
            }
            const turn = await chat.send(target.id, current.requestId, content);
            const known = new Set(target.messages.map(message => message.id));
            target.messages.push(...turn.filter(message => !known.has(message.id)));
            current.draft = "";
            current.image = undefined;
            current.requestId = undefined;
        } catch (cause) {
            current.error = errorMessage(cause, "No se pudo enviar el mensaje.");
        } finally {
            current.sending = false;
        }
    }

    return {
        conversations, activeConversationId, activeConversation, composers, composer, hasPending, isLoading, error,
        getAllConversations, selectConversation, createConversation, deleteConversation, editDraft, attachImage, canSend, sendMessage,
    };
});
