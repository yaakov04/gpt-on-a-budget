// Wire format: arguments use camelCase, serialized Rust structs use snake_case.
export type MessageContent = string | Array<
    | { type: "text"; text: string }
    | { type: "image_url"; image_url: { url: string } }
>;

export interface MessageDto {
    id: number;
    conversation_id: number;
    role: string;
    content: string;
    created_at: string;
}

export interface ConversationDto {
    id: number;
    title: string;
    llm_model_id: number;
    created_at: string;
    messages: MessageDto[];
}

export interface ModelDto {
    id: number;
    provider_id: number;
    model_name: string;
    is_default: boolean;
}

export interface Commands {
    get_all_conversation: [undefined, ConversationDto[]];
    create_conversation: [{ title: string; llmModelId?: number }, ConversationDto];
    delete_conversation_by_id: [{ conversationId: number }, number];
    get_available_models: [undefined, ModelDto[]];
    get_default_model: [undefined, ModelDto];
    set_default_model: [{ modelId: number }, void];
    chat_with_llm: [
        { conversationId: number; requestId: string; content: MessageContent },
        { user: MessageDto; assistant: MessageDto }
    ];
    set_api_key: [{ apiKey: string }, void];
    has_api_key: [undefined, boolean];
    delete_api_key: [undefined, void];
}
