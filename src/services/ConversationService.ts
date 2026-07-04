import { invoke } from "@tauri-apps/api/core";
import { IConversation } from "../interfaces/ConversationInterface";

export const getAll = async (): Promise<IConversation[]> => {
    try {
        const rawResult = await invoke<any[]>('get_all_conversation');

        const result: IConversation[] = rawResult.map(item => {
            const messages = item.messages.map((msg: any) => ({
                id: msg.id,
                conversationId: msg.conversation_id,
                role: msg.role,
                content: msg.content,
                createdAt: msg.created_at
            }));

            const conversation = {
                id: item.id,
                title: item.title,
                llmModelId: item.llm_model_id,
                createdAt: item.created_at,
                messages: messages
            }

            return conversation;
        });

        return result;
    } catch (error) {
        console.error(error);
        throw error;
    }
}

export const create = async (title: string, llmModelId: number): Promise<IConversation> => {
    try {
        const rawResult = await invoke<any>('create_conversation', {
            title,
            llmModelId
        });

        const result: IConversation = {
            id: rawResult.id,
            title: rawResult.title,
            llmModelId: rawResult.llm_model_id,
            createdAt: rawResult.created_at,
            messages: rawResult.messages.map((msg: any) => ({
                id: msg.id,
                conversationId: msg.conversation_id,
                role: msg.role,
                content: msg.content,
                createdAt: msg.created_at
            }))
        }

        return result;
    } catch (error) {
        console.error(error);
        throw error;
    }
}

export const deleteById = async (conversationId: number) => {
    try {
        const resultId = await invoke<number>('delete_conversation_by_id', {conversationId})
        return resultId;
    } catch (error) {
        console.error(error);
        throw error;
    }
}
