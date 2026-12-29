import type { MessageContent } from "./TauriContracts";

export interface IConversation {
    id: number,
    title: string,
    llmModelId: number,
    createdAt: string,
    messages: IMessage[]
}

export interface IMessage {
    id: number,
    conversationId: number,
    role: string,
    content: MessageContent,
    createdAt: string
}
