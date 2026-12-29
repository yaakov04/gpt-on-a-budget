import type { IConversation } from "../interfaces/ConversationInterface";
import type { ConversationDto } from "../interfaces/TauriContracts";
import { call, safeId } from "./tauri";

function fromDto(row: ConversationDto): IConversation {
    return {
        id: safeId(row.id),
        title: row.title,
        llmModelId: safeId(row.llm_model_id),
        createdAt: row.created_at,
        messages: row.messages.map(message => ({
            id: safeId(message.id),
            conversationId: safeId(message.conversation_id),
            role: message.role,
            content: message.content,
            createdAt: message.created_at,
        })),
    };
}

export async function getAll(): Promise<IConversation[]> {
    return (await call("get_all_conversation")).map(fromDto);
}

export async function create(title: string, llmModelId?: number): Promise<IConversation> {
    return fromDto(await call("create_conversation", { title, llmModelId }));
}

export async function deleteById(conversationId: number): Promise<number> {
    return safeId(await call("delete_conversation_by_id", { conversationId }));
}
