<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import AppLayout from '../../../components/AppLayout.vue';
import SearchBox from '../../../components/fraud/SearchBox.vue';

type Risk = 'low' | 'medium' | 'high' | 'critical';

interface Check {
    target: string;
    target_label: string;
    value: string;
    risk: Risk;
    risk_label: string;
    signals: { risk: Risk; message: string }[];
    facts: { label: string; value: string }[];
    reports: { category: string; description: string; evidence: string | null; reported_at: string }[];
    pending_reports: number;
}

const props = defineProps<{
    q: string;
    check: Check | null;
}>();

const tones: Record<Risk, { card: string; dot: string; icon: string }> = {
    low: { card: 'border-emerald-500/30 bg-emerald-500/10', dot: 'text-emerald-400', icon: '✓' },
    medium: { card: 'border-amber-500/30 bg-amber-500/10', dot: 'text-amber-400', icon: '!' },
    high: { card: 'border-orange-500/30 bg-orange-500/10', dot: 'text-orange-400', icon: '!' },
    critical: { card: 'border-red-500/40 bg-red-500/15', dot: 'text-red-400', icon: '✕' },
};

const tone = computed(() => tones[props.check?.risk ?? 'low']);
const reportUrl = computed(() => `/reports/create?q=${encodeURIComponent(props.check?.value ?? props.q)}`);
</script>

<template>
    <Head :title="check ? `${check.risk_label} — ${check.value}` : 'Vérification'" />

    <AppLayout>
        <SearchBox :initial="q" />

        <div v-if="!check" class="mt-8 rounded-2xl border border-white/10 bg-white/5 p-6 text-slate-300">
            <p class="font-medium text-white">Format non reconnu.</p>
            <p class="mt-1 text-sm">
                Essayez une adresse Bitcoin (bc1…, 1…, 3…), Ethereum (0x…), Tron (T…), un site web, un numéro de
                téléphone avec l'indicatif (+225…), un e-mail ou un compte Telegram (@nom).
            </p>
        </div>

        <template v-else>
            <section class="mt-8 rounded-2xl border p-6" :class="tone.card">
                <p class="text-sm text-slate-400">{{ check.target_label }}</p>
                <p class="mt-1 font-mono text-lg break-all">{{ check.value }}</p>
                <p class="mt-4 flex items-center gap-2 text-2xl font-semibold" :class="tone.dot">
                    <span class="grid size-8 place-items-center rounded-full bg-current/15 text-base">{{
                        tone.icon
                    }}</span>
                    {{ check.risk_label }}
                </p>

                <ul v-if="check.signals.length" class="mt-4 flex flex-col gap-2">
                    <li v-for="signal in check.signals" :key="signal.message" class="flex gap-2 text-sm">
                        <span :class="tones[signal.risk].dot">●</span>
                        {{ signal.message }}
                    </li>
                </ul>
                <p v-else class="mt-3 text-sm text-slate-400">
                    Aucun signalement ni signal suspect pour l'instant. Restez prudent : une arnaque récente peut ne pas
                    encore être connue.
                </p>
            </section>

            <div class="mt-6 grid gap-6 lg:grid-cols-5">
                <section v-if="check.facts.length" class="rounded-2xl bg-white/5 p-5 lg:col-span-2">
                    <h2 class="mb-3 text-sm font-medium tracking-wide text-slate-400 uppercase">Données publiques</h2>
                    <dl class="flex flex-col gap-3 text-sm">
                        <div v-for="fact in check.facts" :key="fact.label" class="flex justify-between gap-4">
                            <dt class="text-slate-400">{{ fact.label }}</dt>
                            <dd class="text-right font-medium">{{ fact.value }}</dd>
                        </div>
                    </dl>
                </section>

                <section class="flex flex-col gap-3" :class="check.facts.length ? 'lg:col-span-3' : 'lg:col-span-5'">
                    <h2 class="text-sm font-medium tracking-wide text-slate-400 uppercase">
                        Signalements vérifiés ({{ check.reports.length }})
                    </h2>
                    <p v-if="check.pending_reports" class="text-sm text-amber-300">
                        {{ check.pending_reports }} signalement(s) en cours de vérification.
                    </p>
                    <article v-for="(report, index) in check.reports" :key="index" class="rounded-2xl bg-white/5 p-4">
                        <div class="flex justify-between text-xs text-slate-400">
                            <span class="font-medium text-red-300">{{ report.category }}</span>
                            <span>{{ report.reported_at }}</span>
                        </div>
                        <p class="mt-2 text-sm whitespace-pre-line">{{ report.description }}</p>
                        <p
                            v-if="report.evidence"
                            class="mt-2 font-mono text-xs break-all whitespace-pre-line text-slate-400"
                        >
                            {{ report.evidence }}
                        </p>
                    </article>
                    <p v-if="!check.reports.length" class="text-sm text-slate-500">Aucun signalement publié.</p>

                    <Link
                        :href="reportUrl"
                        class="self-start rounded-xl border border-white/10 px-4 py-2 text-sm font-medium transition hover:bg-white/5"
                    >
                        🚩 Signaler cette {{ check.target_label.toLowerCase() }}
                    </Link>
                </section>
            </div>
        </template>
    </AppLayout>
</template>
