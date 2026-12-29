import assert from "node:assert/strict";
import { after, beforeEach, test } from "node:test";
import { createServer } from "vite";
import { createPinia, setActivePinia } from "pinia";
import { mockIPC } from "@tauri-apps/api/mocks";

const vite = await createServer({
    configFile: false,
    server: { middlewareMode: true, hmr: false, watch: null },
    optimizeDeps: { noDiscovery: true },
});
after(async () => {
    delete globalThis.window;
    await vite.close();
});
const { useConversationsStore } = await vite.ssrLoadModule("/src/stores/conversationStore.ts");
const { useSettingsStore } = await vite.ssrLoadModule("/src/stores/settingsStore.ts");
const { useLlmStore } = await vite.ssrLoadModule("/src/stores/llmStore.ts");
const { renderReply, isInlineImage, readAttachment } = await vite.ssrLoadModule("/src/services/messageContent.ts");

beforeEach(() => {
    globalThis.window = { crypto: globalThis.crypto };
    setActivePinia(createPinia());
});

const conversation = id => ({ id, title: `Chat ${id}`, llm_model_id: 1, created_at: "today", messages: [] });
const message = (id, conversation_id, role, content) => ({
    id, conversation_id, role, content, created_at: "today",
});
const turn = id => ({
    user: message(1, id, "user", JSON.stringify("consulta")),
    assistant: message(2, id, "assistant", JSON.stringify("respuesta")),
});

test("un cambio de chat conserva el destino de la respuesta y ambos borradores", async () => {
    const chats = useConversationsStore();
    let resolve;
    const pending = new Promise(done => { resolve = done; });
    const calls = [];
    mockIPC((cmd, args) => {
        if (cmd === "get_all_conversation") return [conversation(1), conversation(2)];
        calls.push([cmd, args]);
        return pending;
    });
    await chats.getAllConversations();
    chats.editDraft("consulta");
    const request = chats.sendMessage();
    assert.equal(chats.composer.sending, true);
    await chats.sendMessage();
    await chats.deleteConversation(1);
    chats.selectConversation(2);
    chats.editDraft("otra consulta");
    assert.equal(chats.composer.sending, false);
    resolve(turn(1));
    await request;
    assert.equal(calls.length, 1);
    assert.equal(calls[0][0], "chat_with_llm");
    assert.equal(calls[0][1].conversationId, 1);
    assert.equal(chats.activeConversation.messages.length, 0);
    assert.equal(chats.composer.draft, "otra consulta");
    chats.selectConversation(1);
    assert.equal(chats.composer.draft, "");
    assert.deepEqual(chats.activeConversation.messages.map(m => m.content), ["consulta", "respuesta"]);
});

test("reintentar conserva requestId y no duplica turnos recuperados del historial", async () => {
    const chats = useConversationsStore();
    const requests = [];
    mockIPC((cmd, args) => {
        if (cmd === "get_all_conversation") {
            return [{ ...conversation(1), messages: requests.length ? Object.values(turn(1)) : [] }];
        }
        requests.push(args.requestId);
        if (requests.length === 1) throw "Sin conexión";
        return turn(1);
    });
    await chats.getAllConversations();
    chats.editDraft("consulta");
    await chats.sendMessage();
    assert.equal(chats.composer.error, "Sin conexión");
    assert.equal(chats.composer.draft, "consulta");
    assert.equal(chats.composer.sending, false);
    await chats.getAllConversations();
    await chats.sendMessage();
    assert.ok(requests[0]);
    assert.equal(requests[0], requests[1]);
    assert.equal(chats.activeConversation.messages.length, 2);
    assert.equal(chats.composer.error, "");
    chats.editDraft("consulta");
    await chats.sendMessage();
    assert.notEqual(requests[2], requests[0]);
});

test("crear selecciona el chat y borrar el activo selecciona otro o limpia el estado", async () => {
    const chats = useConversationsStore();
    mockIPC((cmd, args) => {
        if (cmd === "create_conversation") return conversation(2);
        if (cmd === "delete_conversation_by_id") return args.conversationId;
        return [{ ...conversation(1), messages: [
            message(1, 1, "user", "texto antiguo"),
            message(2, 1, "user", '[{"type":"text","text":"bloque"}]'),
        ] }];
    });
    await chats.getAllConversations();
    await chats.createConversation();
    assert.equal(chats.activeConversationId, 2);
    await chats.deleteConversation(2);
    assert.equal(chats.activeConversationId, 1);
    assert.equal(chats.activeConversation.messages[0].content, "texto antiguo");
    assert.equal(chats.activeConversation.messages[1].content[0].text, "bloque");
    await chats.deleteConversation(1);
    assert.equal(chats.activeConversation, null);
    assert.equal(chats.composer, undefined);
});

test("el modelo predeterminado solo cambia tras la confirmación del backend", async () => {
    const store = useLlmStore();
    let fail = true;
    mockIPC((cmd, args) => {
        if (cmd === "get_available_models") return [1, 2].map(id => ({
            id, model_name: `modelo ${id}`, provider_id: 1, is_default: id === 1,
        }));
        if (fail) throw "Modelo no disponible";
        assert.equal(args.modelId, 2);
    });
    await store.loadModels();
    await store.selectModel(2);
    assert.equal(store.selectedModel.id, 1);
    assert.ok(store.error);
    fail = false;
    await store.selectModel(2);
    assert.equal(store.selectedModel.modelName, "modelo 2");
    assert.equal(store.error, "");
});

test("el llavero inaccesible se distingue de una clave ausente y Pinia no conserva la clave", async () => {
    const store = useSettingsStore();
    const value = crypto.randomUUID();
    const calls = [];
    mockIPC((cmd, args) => {
        calls.push(cmd);
        if (calls.length === 1) throw new Error("Llavero bloqueado");
        if (cmd === "has_api_key") return false;
        if (cmd === "set_api_key") assert.equal(args.apiKey, value);
    });
    await store.checkApiKey();
    assert.equal(store.isApiKeySet, null);
    assert.ok(store.error);
    await store.checkApiKey();
    assert.equal(store.isApiKeySet, false);
    await store.saveApiKey(() => value);
    assert.equal(store.isApiKeySet, true);
    assert.ok(!JSON.stringify(store.$state).includes(value));
    await store.deleteApiKey();
    assert.equal(store.isApiKeySet, false);
    assert.deepEqual(calls, ["has_api_key", "has_api_key", "set_api_key", "delete_api_key"]);
});

test("las respuestas conservan el formato sin cargar recursos externos ni ejecutar HTML", () => {
    const html = renderReply('**texto** <img src=x> ![foto](https://example.org/a) [link](https://example.org)');
    assert.match(html, /<strong>texto<\/strong>/);
    assert.doesNotMatch(html, /<img|<a /);
    assert.equal(isInlineImage("https://example.org/a.jpg"), false);
    assert.equal(isInlineImage("data:image/svg+xml;base64,AA=="), false);
    assert.equal(isInlineImage("data:image/png;base64,AA=="), true);
});

test("los adjuntos se quedan en su conversación y solo se eliminan al confirmar el envío", async t => {
    await assert.rejects(readAttachment({ type: "image/svg+xml", size: 2 }));
    await assert.rejects(readAttachment({ type: "image/png", size: 6 * 1024 * 1024 }));
    const url = "data:image/png;base64,AA==";
    globalThis.FileReader = class {
        readAsDataURL() {
            this.result = url;
            queueMicrotask(() => this.onload());
        }
    };
    t.after(() => { delete globalThis.FileReader; });
    const chats = useConversationsStore();
    const requests = [];
    mockIPC((cmd, args) => {
        if (cmd === "get_all_conversation") return [conversation(1), conversation(2)];
        requests.push(args);
        if (requests.length === 1) throw "Sin conexión";
        return turn(1);
    });
    await chats.getAllConversations();
    const reading = chats.attachImage({ type: "image/png", size: 1 });
    chats.selectConversation(2);
    await reading;
    assert.equal(chats.composer.image, undefined);
    chats.selectConversation(1);
    assert.equal(chats.canSend, true);
    chats.editDraft("consulta");
    await chats.sendMessage();
    assert.equal(chats.composer.image, url);
    await chats.sendMessage();
    assert.deepEqual(requests[0].content, [
        { type: "text", text: "consulta" },
        { type: "image_url", image_url: { url } },
    ]);
    assert.deepEqual(requests[1], requests[0]);
    assert.equal(chats.composer.image, undefined);
});
