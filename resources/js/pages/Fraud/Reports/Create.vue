<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import AppLayout from '../../../components/AppLayout.vue';

interface Option {
    value: string;
    label: string;
}

const props = defineProps<{
    targets: Option[];
    categories: Option[];
    target: string | null;
    value: string | null;
}>();

const form = useForm({
    target: props.target ?? 'website',
    value: props.value ?? '',
    category: 'phishing',
    description: '',
    evidence: '',
    contact: '',
    truthful: false,
});

const field =
    'w-full rounded-xl border border-white/10 bg-white/5 px-3 py-2.5 text-white placeholder:text-slate-500 focus:border-sky-400 focus:outline-none';
</script>

<template>
    <Head title="Signaler une arnaque" />

    <AppLayout>
        <div class="mx-auto max-w-2xl">
            <h1 class="text-3xl font-semibold tracking-tight">Signaler une arnaque</h1>
            <p class="mt-2 text-slate-400">
                Décrivez les faits le plus précisément possible. Un modérateur vérifie chaque signalement avant de le
                publier. Votre contact reste privé.
            </p>

            <form class="mt-8 flex flex-col gap-5" @submit.prevent="form.post('/reports')">
                <div class="grid gap-5 sm:grid-cols-2">
                    <label class="flex flex-col gap-1.5 text-sm">
                        Ce que vous signalez
                        <select v-model="form.target" :class="field">
                            <option v-for="option in targets" :key="option.value" :value="option.value">
                                {{ option.label }}
                            </option>
                        </select>
                        <span v-if="form.errors.target" class="text-red-400">{{ form.errors.target }}</span>
                    </label>
                    <label class="flex flex-col gap-1.5 text-sm">
                        Type d'arnaque
                        <select v-model="form.category" :class="field">
                            <option v-for="option in categories" :key="option.value" :value="option.value">
                                {{ option.label }}
                            </option>
                        </select>
                        <span v-if="form.errors.category" class="text-red-400">{{ form.errors.category }}</span>
                    </label>
                </div>

                <label class="flex flex-col gap-1.5 text-sm">
                    Adresse, site, numéro ou compte
                    <input
                        v-model="form.value"
                        :class="[field, 'font-mono']"
                        placeholder="ex. bc1q… ou site-suspect.com"
                    />
                    <span v-if="form.errors.value" class="text-red-400">{{ form.errors.value }}</span>
                </label>

                <label class="flex flex-col gap-1.5 text-sm">
                    Que s'est-il passé ?
                    <textarea
                        v-model="form.description"
                        rows="5"
                        :class="field"
                        placeholder="Comment le contact a commencé, ce qui vous a été promis, ce que vous avez payé…"
                    />
                    <span v-if="form.errors.description" class="text-red-400">{{ form.errors.description }}</span>
                </label>

                <label class="flex flex-col gap-1.5 text-sm">
                    Preuves <span class="text-slate-500">(facultatif : liens, identifiants de transaction…)</span>
                    <textarea v-model="form.evidence" rows="3" :class="[field, 'font-mono text-xs']" />
                    <span v-if="form.errors.evidence" class="text-red-400">{{ form.errors.evidence }}</span>
                </label>

                <label class="flex flex-col gap-1.5 text-sm">
                    Votre contact <span class="text-slate-500">(facultatif, jamais publié)</span>
                    <input v-model="form.contact" :class="field" placeholder="e-mail ou @telegram" />
                    <span v-if="form.errors.contact" class="text-red-400">{{ form.errors.contact }}</span>
                </label>

                <label class="flex items-start gap-3 text-sm text-slate-300">
                    <input v-model="form.truthful" type="checkbox" class="mt-0.5 size-4 accent-sky-500" />
                    Je certifie que ce signalement est sincère et repose sur des faits que j'ai vécus ou constatés.
                </label>
                <span v-if="form.errors.truthful" class="-mt-3 text-sm text-red-400">{{ form.errors.truthful }}</span>

                <button
                    type="submit"
                    :disabled="form.processing"
                    class="self-start rounded-xl bg-sky-500 px-6 py-3 font-semibold text-sky-950 transition hover:bg-sky-400 disabled:opacity-50"
                >
                    Envoyer le signalement
                </button>
            </form>
        </div>
    </AppLayout>
</template>
