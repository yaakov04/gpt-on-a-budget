import type { IMessage } from "../interfaces/ConversationInterface";
import type { MessageContent, MessageDto } from "../interfaces/TauriContracts";
import { call, safeId } from "./tauri";

function decodeContent(raw: string): MessageContent {
    try {
        const value: unknown = JSON.parse(raw);
        if (typeof value === "string") return value;
        if (Array.isArray(value) && value.length && value.every(block =>
            (block?.type === "text" && typeof block.text === "string") ||
            (block?.type === "image_url" && typeof block.image_url?.url === "string")
        )) return value;
    } catch {
        // Legacy messages can contain plain text.
    }
    return raw;
}

export function messageFromDto(row: MessageDto, conversationId: number): IMessage {
    if (row.conversation_id !== conversationId) throw new Error("Conversación incorrecta");
    return {
        id: safeId(row.id),
        conversationId: safeId(row.conversation_id),
        role: row.role,
        content: decodeContent(row.content),
        createdAt: row.created_at,
    };
}

export async function send(conversationId: number, requestId: string, content: MessageContent) {
    const { user, assistant } = await call("chat_with_llm", { conversationId, requestId, content });
    return [messageFromDto(user, conversationId), messageFromDto(assistant, conversationId)];
}
