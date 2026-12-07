<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { computed, onMounted, ref } from 'vue';

interface Whale {
    txid: string;
    block_height: number;
    amount_btc: number;
    amount_usd: number;
    url: string;
    seen_at: string;
}

interface Subscription {
    active: boolean;
    min_btc: number;
}

const props = defineProps<{
    whales: Whale[];
    count_today: number;
    btc_today: number;
    min_btc: number;
}>();

const initData = ref('');
const subscription = ref<Subscription | null>(null);
const saving = ref(false);
const error = ref('');
const saved = ref(false);

const thresholds = computed(() => [50, 100, 250, 500, 1000, 5000].filter((btc) => btc >= props.min_btc));

const btc = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 2 });
const whole = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 0 });
const usd = new Intl.NumberFormat('fr-FR', { style: 'currency', currency: 'USD', maximumFractionDigits: 0 });
const relative = new Intl.RelativeTimeFormat('fr', { numeric: 'auto' });

function ago(date: string) {
    const minutes = Math.round((new Date(date).getTime() - Date.now()) / 60000);
    if (Math.abs(minutes) < 60) return relative.format(minutes, 'minute');
    if (Math.abs(minutes) < 60 * 24) return relative.format(Math.round(minutes / 60), 'hour');
    return relative.format(Math.round(minutes / 1440), 'day');
}

function size(whale: Whale) {
    if (whale.amount_btc >= 10000) return '🐋🐋🐋';
    if (whale.amount_btc >= 1000) return '🐋🐋';
    return '🐋';
}

function open(whale: Whale) {
    const telegram = window.Telegram?.WebApp;
    if (telegram?.initData) telegram.openLink(whale.url);
    else window.open(whale.url, '_blank', 'noopener');
}

async function request(changes?: Subscription) {
    const headers = {
        Accept: 'application/json',
        'Content-Type': 'application/json',
        'X-Telegram-Init-Data': initData.value,
    };
    const response = changes
        ? await fetch('/api/mini-app/subscription', { method: 'PUT', headers, body: JSON.stringify(changes) })
        : await fetch('/api/mini-app/subscription', { headers });
    const data = await response.json();
    if (!response.ok) throw new Error(data?.errors?.min_btc?.[0] ?? data?.message ?? 'Erreur inattendue');
    return data as Subscription;
}

async function save(changes: Partial<Subscription>) {
    if (!subscription.value) return;
    const next = { ...subscription.value, ...changes };
    saving.value = true;
    error.value = '';
    try {
        subscription.value = await request(next);
        saved.value = true;
        setTimeout(() => (saved.value = false), 1500);
        window.Telegram?.WebApp?.HapticFeedback?.notificationOccurred('success');
    } catch (failure) {
        error.value = (failure as Error).message;
        window.Telegram?.WebApp?.HapticFeedback?.notificationOccurred('error');
    } finally {
        saving.value = false;
    }
}

onMounted(async () => {
    const telegram = window.Telegram?.WebApp;
    telegram?.ready();
    telegram?.expand();

    initData.value = telegram?.initData ?? '';
    if (!initData.value) return;

    try {
        subscription.value = await request();
    } catch (failure) {
        error.value = (failure as Error).message;
    }
});
</script>

<template>
    <Head title="Baleines Bitcoin" />

    <div class="tg min-h-screen px-4 pt-5 pb-10">
        <main class="mx-auto flex max-w-lg flex-col gap-5">
            <header class="flex flex-col gap-1">
                <h1 class="text-2xl font-semibold">🐋 Baleines Bitcoin</h1>
                <p class="tg-hint text-sm">
                    Transferts d'au moins {{ whole.format(min_btc) }} BTC repérés à chaque nouveau bloc.
                </p>
                <a href="/" class="tg-button mt-2 self-start rounded-full px-4 py-1.5 text-sm font-medium">
                    🛡 Vérifier une adresse, un site ou un numéro
                </a>
            </header>

            <section class="grid grid-cols-2 gap-3">
                <div class="tg-card rounded-2xl p-4">
                    <p class="tg-hint text-xs">Baleines (24 h)</p>
                    <p class="mt-1 text-2xl font-semibold">{{ count_today }}</p>
                </div>
                <div class="tg-card rounded-2xl p-4">
                    <p class="tg-hint text-xs">BTC déplacés (24 h)</p>
                    <p class="mt-1 text-2xl font-semibold">{{ whole.format(btc_today) }}</p>
                </div>
            </section>

            <section v-if="subscription" class="tg-card flex flex-col gap-4 rounded-2xl p-4">
                <label class="flex items-center justify-between gap-4">
                    <span class="font-medium">Recevoir les alertes</span>
                    <input
                        type="checkbox"
                        class="size-5 accent-[var(--tg-theme-button-color,#2ea6ff)]"
                        :checked="subscription.active"
                        :disabled="saving"
                        @change="save({ active: !subscription.active })"
                    />
                </label>

                <div class="flex flex-col gap-2">
                    <p class="tg-hint text-sm">M'alerter à partir de :</p>
                    <div class="flex flex-wrap gap-2">
                        <button
                            v-for="value in thresholds"
                            :key="value"
                            type="button"
                            :disabled="saving"
                            class="rounded-full px-3 py-1.5 text-sm font-medium transition"
                            :class="subscription.min_btc === value ? 'tg-button' : 'tg-chip'"
                            @click="save({ min_btc: value, active: true })"
                        >
                            {{ whole.format(value) }} BTC
                        </button>
                    </div>
                </div>

                <p v-if="saved" class="text-sm text-emerald-500">✓ Enregistré</p>
                <p v-if="error" class="text-sm text-red-500">{{ error }}</p>
            </section>

            <p v-else-if="!initData" class="tg-card tg-hint rounded-2xl p-4 text-sm">
                Ouvre cette page depuis le bot Telegram pour régler tes alertes.
            </p>

            <section class="flex flex-col gap-2">
                <h2 class="tg-hint px-1 text-xs font-medium tracking-wide uppercase">Dernières baleines</h2>

                <p v-if="whales.length === 0" class="tg-card tg-hint rounded-2xl p-6 text-center text-sm">
                    Aucune baleine repérée pour l'instant. Le prochain bloc arrive en ~10 minutes 👀
                </p>

                <ul
                    v-else
                    class="tg-card divide-y divide-[var(--tg-theme-section-separator-color,#ffffff14)] overflow-hidden rounded-2xl"
                >
                    <li v-for="whale in whales" :key="whale.txid">
                        <button
                            type="button"
                            class="flex w-full items-center gap-3 px-4 py-3 text-left transition active:opacity-60"
                            @click="open(whale)"
                        >
                            <span class="text-xl">{{ size(whale) }}</span>
                            <span class="flex grow flex-col">
                                <span class="font-semibold">{{ btc.format(whale.amount_btc) }} BTC</span>
                                <span class="tg-hint text-xs">
                                    {{ usd.format(whale.amount_usd) }} · bloc {{ whole.format(whale.block_height) }}
                                </span>
                            </span>
                            <span class="tg-hint shrink-0 text-xs">{{ ago(whale.seen_at) }}</span>
                        </button>
                    </li>
                </ul>
            </section>
        </main>
    </div>
</template>

<style scoped>
.tg {
    background: var(--tg-theme-secondary-bg-color, #0f1419);
    color: var(--tg-theme-text-color, #f5f5f5);
}

.tg-card {
    background: var(--tg-theme-section-bg-color, var(--tg-theme-bg-color, #1c2329));
}

.tg-hint {
    color: var(--tg-theme-hint-color, #8b96a1);
}

.tg-button {
    background: var(--tg-theme-button-color, #2ea6ff);
    color: var(--tg-theme-button-text-color, #ffffff);
}

.tg-chip {
    background: var(--tg-theme-secondary-bg-color, #0f1419);
    color: var(--tg-theme-text-color, #f5f5f5);
}
</style>
