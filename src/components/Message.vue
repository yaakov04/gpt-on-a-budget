<script setup lang="ts">
import { computed } from "vue";
import { Layers } from "lucide-vue-next";
import type { IMessage } from "../interfaces/ConversationInterface";
import { isInlineImage, renderReply } from "../services/messageContent";

const props = defineProps<{ message: IMessage }>();
const reply = computed(() => props.message.role === "assistant" && typeof props.message.content === "string"
    ? renderReply(props.message.content) : null);
</script>

<template>
    <article :aria-label="message.role === 'user' ? 'Tú' : 'Asistente'"
        class="min-w-0 leading-7 wrap-anywhere"
        :class="message.role === 'user' ? 'ml-auto w-fit max-w-[85%] rounded-2xl rounded-br-sm bg-white/8 px-4 py-2.5' : ''">
        <h3 v-if="message.role !== 'user'" class="mb-2 flex items-center gap-2 font-semibold">
            <Layers :size="17" class="text-emerald-300" /> Asistente
        </h3>
        <div v-if="reply !== null" class="prose prose-sm prose-invert max-w-none overflow-x-auto prose-pre:bg-black/30" v-html="reply" />
        <p v-else-if="typeof message.content === 'string'" class="whitespace-pre-wrap">{{ message.content }}</p>
        <template v-else v-for="(block, index) in message.content" :key="index">
            <p v-if="block.type === 'text'" class="whitespace-pre-wrap">{{ block.text }}</p>
            <img v-else-if="isInlineImage(block.image_url.url)" :src="block.image_url.url"
                alt="Imagen adjunta" class="my-2 max-h-72 rounded-xl object-contain" />
            <span v-else class="text-zinc-400">Imagen no disponible</span>
        </template>
    </article>
</template>
