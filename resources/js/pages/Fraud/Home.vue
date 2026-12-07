<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import AppLayout from '../../components/AppLayout.vue';
import SearchBox from '../../components/fraud/SearchBox.vue';

interface RecentReport {
    id: number;
    target: string;
    value: string;
    category: string;
    reported_at: string;
}

defineProps<{
    reports_count: number;
    recent: RecentReport[];
}>();

const examples = ['bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh', 'binance-support-help.com', '@metamask_assistance'];
</script>

<template>
    <Head title="Vigie — vérifier avant de payer" />

    <AppLayout>
        <section class="mx-auto flex max-w-2xl flex-col items-center gap-6 py-10 text-center">
            <h1 class="text-4xl font-semibold tracking-tight sm:text-5xl">Vérifiez avant de payer.</h1>
            <p class="max-w-lg text-slate-400">
                Adresses Bitcoin, Ethereum et Tron, sites web, numéros de téléphone, e-mails et comptes Telegram : Vigie
                croise les signalements de la communauté avec les données publiques.
            </p>
            <SearchBox large />
            <div class="flex flex-wrap justify-center gap-2 text-xs text-slate-500">
                Exemples :
                <button
                    v-for="example in examples"
                    :key="example"
                    type="button"
                    class="max-w-48 truncate rounded-full bg-white/5 px-2.5 py-1 font-mono hover:text-slate-300"
                    @click="router.get('/check', { q: example })"
                >
                    {{ example }}
                </button>
            </div>
        </section>

        <section class="grid gap-4 sm:grid-cols-3">
            <div class="rounded-2xl bg-white/5 p-5">
                <p class="text-3xl font-semibold">{{ reports_count }}</p>
                <p class="mt-1 text-sm text-slate-400">signalements vérifiés</p>
            </div>
            <div class="rounded-2xl bg-white/5 p-5 sm:col-span-2">
                <p class="font-medium">Victime ou témoin d'une arnaque ?</p>
                <p class="mt-1 text-sm text-slate-400">
                    Votre signalement protège les prochaines victimes. Il est relu avant publication.
                </p>
                <Link
                    href="/reports/create"
                    class="mt-3 inline-block text-sm font-semibold text-sky-400 hover:underline"
                >
                    Signaler une arnaque →
                </Link>
            </div>
        </section>

        <section v-if="recent.length" class="mt-10">
            <h2 class="mb-3 text-sm font-medium tracking-wide text-slate-400 uppercase">Derniers signalements</h2>
            <ul class="grid gap-3 sm:grid-cols-2">
                <li v-for="report in recent" :key="report.id" class="rounded-2xl bg-white/5 p-4">
                    <div class="flex items-center justify-between gap-3 text-xs text-slate-400">
                        <span>{{ report.target }} · {{ report.category }}</span>
                        <span>{{ report.reported_at }}</span>
                    </div>
                    <p class="mt-2 truncate font-mono text-sm text-red-300">{{ report.value }}</p>
                </li>
            </ul>
        </section>
    </AppLayout>
</template>
