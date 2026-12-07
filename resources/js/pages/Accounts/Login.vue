<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import AppLayout from '../../components/AppLayout.vue';

const form = useForm({ email: '', password: '', remember: false });

const field =
    'w-full rounded-xl border border-white/10 bg-white/5 px-3 py-2.5 text-white focus:border-sky-400 focus:outline-none';
</script>

<template>
    <Head title="Connexion modérateur" />

    <AppLayout>
        <form
            class="mx-auto flex max-w-sm flex-col gap-4"
            @submit.prevent="form.post('/login', { onFinish: () => form.reset('password') })"
        >
            <h1 class="text-2xl font-semibold">Espace modérateur</h1>
            <label class="flex flex-col gap-1.5 text-sm">
                E-mail
                <input v-model="form.email" type="email" autocomplete="username" :class="field" />
                <span v-if="form.errors.email" class="text-red-400">{{ form.errors.email }}</span>
            </label>
            <label class="flex flex-col gap-1.5 text-sm">
                Mot de passe
                <input v-model="form.password" type="password" autocomplete="current-password" :class="field" />
                <span v-if="form.errors.password" class="text-red-400">{{ form.errors.password }}</span>
            </label>
            <label class="flex items-center gap-2 text-sm text-slate-300">
                <input v-model="form.remember" type="checkbox" class="accent-sky-500" />
                Rester connecté
            </label>
            <button
                type="submit"
                :disabled="form.processing"
                class="rounded-xl bg-sky-500 py-2.5 font-semibold text-sky-950 transition hover:bg-sky-400 disabled:opacity-50"
            >
                Se connecter
            </button>
        </form>
    </AppLayout>
</template>
