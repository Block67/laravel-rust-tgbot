<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';

const props = withDefaults(defineProps<{ initial?: string; large?: boolean }>(), { initial: '', large: false });

const query = ref(props.initial);

function search() {
    const q = query.value.trim();
    if (q) router.get('/check', { q });
}
</script>

<template>
    <form class="flex w-full gap-2" @submit.prevent="search">
        <input
            v-model="query"
            type="search"
            autocomplete="off"
            spellcheck="false"
            placeholder="Adresse crypto, site web, numéro, e-mail ou @compte"
            class="min-w-0 grow rounded-xl border border-white/10 bg-white/5 px-4 text-white placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
            :class="large ? 'py-4 text-lg' : 'py-2.5'"
        />
        <button
            type="submit"
            class="shrink-0 rounded-xl bg-sky-500 px-5 font-semibold text-sky-950 transition hover:bg-sky-400"
        >
            Vérifier
        </button>
    </form>
</template>
