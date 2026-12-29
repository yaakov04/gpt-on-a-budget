<script setup lang="ts">
import { onMounted, ref } from "vue";
import ApiKeyModal from "./components/ApiKeyModal.vue";
import ChatView from "./components/ChatView.vue";
import Sidebar from "./components/Sidebar.vue";
import { useConversationsStore } from "./stores/conversationStore";
import { useLlmStore } from "./stores/llmStore";
import { useSettingsStore } from "./stores/settingsStore";

const chats = useConversationsStore();
const models = useLlmStore();
const settings = useSettingsStore();
const keyModal = ref<InstanceType<typeof ApiKeyModal>>();
const menu = ref<HTMLDialogElement>();
const menuOpen = ref(false);

function openMenu() {
    menuOpen.value = true;
    menu.value?.showModal();
}

onMounted(() => {
    void chats.getAllConversations();
    void models.loadModels();
    void settings.checkApiKey();
});

function openSettings() {
    menu.value?.close();
    keyModal.value?.open();
}

function createChat() {
    if (!models.selectedModel || !models.canCreate || chats.isLoading) return;
    menu.value?.close();
    void chats.createConversation(models.selectedModel.id);
}
</script>

<template>
    <div class="flex h-dvh bg-[#1b1c1f] text-sm text-zinc-100">
        <Sidebar class="max-sm:hidden" @settings="openSettings" @create="createChat" />
        <ChatView @settings="openSettings" @create="createChat" @menu="openMenu" />
        <dialog ref="menu" class="drawer" aria-label="Menú de conversaciones" @close="menuOpen = false" @click.self="menu?.close()">
            <Sidebar v-if="menuOpen" @close="menu?.close()" @settings="openSettings" @create="createChat" />
        </dialog>
        <ApiKeyModal ref="keyModal" />
    </div>
</template>
