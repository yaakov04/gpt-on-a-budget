import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { IConversation } from "../interfaces/ConversationInterface";
import { create, deleteById, getAll } from "../services/ConversationService";


export const useConversationsStore = defineStore("conversations", () => {
    const conversations = ref<IConversation[]>([]);
    const activeConversationId = ref<number | null>(null);

    const activeConversation = computed(() => {
        return conversations.value.find(conv => conv.id === activeConversationId.value) || null;
    });

    const getAllConversations = async () => {
        try {
            //
            const result = await getAll();
            conversations.value = result;
        } catch (error) {
            console.error("Failed - getAllConversations", error)
        }
    }

    const createConversation = async (llmModelId: number) => {
        try {
            const numOfConv = conversations.value.length;
            const title = `New chat ${numOfConv}`;
            const createdConversation = await create(title, llmModelId);
            conversations.value.unshift(createdConversation);
        } catch (error) {
            console.error("Failed - createConversation", error)
        }

    }

    const selectConversation = (id: number) => {
        activeConversationId.value = id;
    }

    const deleteConversation = async (id: number) => {
        try {
            const resultId = await deleteById(id);
            const newConversations = conversations.value.filter(c => resultId !== c.id);
            conversations.value = newConversations;
        } catch (error) {
            console.error("Failed - deleteConversation", error)
        }
    }

    return {
        conversations,
        activeConversation,
        getAllConversations,
        createConversation,
        selectConversation,
        deleteConversation
    }
})
