<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import AppLayout from '../../components/AppLayout.vue';

type Status = 'pending' | 'approved' | 'rejected';

interface Report {
    id: number;
    target: string;
    value: string;
    category: string;
    description: string;
    evidence: string | null;
    contact: string | null;
    status: Status;
    created_at: string;
}

defineProps<{
    status: Status;
    counts: Record<Status, number>;
    reports: Report[];
}>();

const tabs: { status: Status; label: string }[] = [
    { status: 'pending', label: 'En attente' },
    { status: 'approved', label: 'Publiés' },
    { status: 'rejected', label: 'Rejetés' },
];

function review(report: Report, status: Status) {
    router.put(`/admin/reports/${report.id}`, { status }, { preserveScroll: true });
}
</script>

<template>
    <Head title="Modération des signalements" />

    <AppLayout>
        <h1 class="text-2xl font-semibold">Modération</h1>

        <nav class="mt-6 flex gap-2 text-sm">
            <Link
                v-for="tab in tabs"
                :key="tab.status"
                :href="`/admin/reports?status=${tab.status}`"
                class="rounded-lg px-3 py-1.5"
                :class="tab.status === status ? 'bg-white/10 text-white' : 'text-slate-400 hover:text-white'"
            >
                {{ tab.label }} <span class="text-slate-500">{{ counts[tab.status] }}</span>
            </Link>
        </nav>

        <p v-if="!reports.length" class="mt-8 text-slate-400">Rien ici pour l'instant.</p>

        <ul class="mt-6 flex flex-col gap-4">
            <li v-for="report in reports" :key="report.id" class="rounded-2xl bg-white/5 p-5">
                <div class="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-400">
                    <span>#{{ report.id }} · {{ report.target }} · {{ report.category }}</span>
                    <span>{{ report.created_at }}</span>
                </div>
                <Link
                    :href="`/check?q=${encodeURIComponent(report.value)}`"
                    class="mt-2 block font-mono break-all text-sky-300 hover:underline"
                >
                    {{ report.value }}
                </Link>
                <p class="mt-3 text-sm whitespace-pre-line">{{ report.description }}</p>
                <p v-if="report.evidence" class="mt-3 font-mono text-xs break-all whitespace-pre-line text-slate-400">
                    {{ report.evidence }}
                </p>
                <p v-if="report.contact" class="mt-3 text-xs text-slate-500">Contact : {{ report.contact }}</p>

                <div class="mt-4 flex gap-2 text-sm">
                    <button
                        v-if="report.status !== 'approved'"
                        type="button"
                        class="rounded-lg bg-emerald-500 px-3 py-1.5 font-semibold text-emerald-950 hover:bg-emerald-400"
                        @click="review(report, 'approved')"
                    >
                        Publier
                    </button>
                    <button
                        v-if="report.status !== 'rejected'"
                        type="button"
                        class="rounded-lg bg-white/10 px-3 py-1.5 hover:bg-white/15"
                        @click="review(report, 'rejected')"
                    >
                        Rejeter
                    </button>
                </div>
            </li>
        </ul>
    </AppLayout>
</template>
