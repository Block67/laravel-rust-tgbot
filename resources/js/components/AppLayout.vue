<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

interface SharedProps {
    user: { name: string; is_admin: boolean } | null;
    [key: string]: unknown;
}

const page = usePage<SharedProps>();
const toast = ref<string | null>(null);

watch(
    () => page.flash,
    (flash) => {
        const message = (flash as Record<string, unknown> | undefined)?.toast;
        if (typeof message !== 'string') return;
        toast.value = message;
        setTimeout(() => (toast.value = null), 4000);
    },
    { immediate: true },
);

const links = computed(() => [
    { href: '/', label: 'Vérifier' },
    { href: '/reports/create', label: 'Signaler' },
    { href: '/app', label: 'Baleines' },
    ...(page.props.user?.is_admin ? [{ href: '/admin/reports', label: 'Modération' }] : []),
]);

function isActive(href: string) {
    const path = page.url.split('?')[0];
    return href === '/' ? path === '/' || path === '/check' : path.startsWith(href);
}
</script>

<template>
    <div class="min-h-screen bg-slate-950 text-slate-100">
        <header class="border-b border-white/5">
            <nav class="mx-auto flex max-w-5xl items-center gap-6 px-5 py-4">
                <Link href="/" class="flex items-center gap-2 text-lg font-semibold tracking-tight">
                    <span class="grid size-8 place-items-center rounded-lg bg-sky-500/15 text-sky-400">🛡</span>
                    Vigie
                </Link>
                <div class="ml-auto flex items-center gap-1 text-sm">
                    <Link
                        v-for="link in links"
                        :key="link.href"
                        :href="link.href"
                        class="rounded-lg px-3 py-1.5 transition"
                        :class="isActive(link.href) ? 'bg-white/10 text-white' : 'text-slate-400 hover:text-white'"
                    >
                        {{ link.label }}
                    </Link>
                    <button
                        v-if="page.props.user"
                        type="button"
                        class="rounded-lg px-3 py-1.5 text-slate-400 transition hover:text-white"
                        @click="router.post('/logout')"
                    >
                        Déconnexion
                    </button>
                </div>
            </nav>
        </header>

        <main class="mx-auto max-w-5xl px-5 py-10">
            <slot />
        </main>

        <footer class="mx-auto max-w-5xl px-5 pb-10 text-xs text-slate-500">
            Les signalements sont publiés après vérification par un modérateur. Un résultat sans signal ne garantit pas
            l'absence d'arnaque.
        </footer>

        <Transition
            enter-from-class="translate-y-4 opacity-0"
            leave-to-class="translate-y-4 opacity-0"
            enter-active-class="transition"
            leave-active-class="transition"
        >
            <div
                v-if="toast"
                class="fixed right-5 bottom-5 max-w-sm rounded-xl bg-emerald-500 px-4 py-3 text-sm font-medium text-emerald-950 shadow-lg"
            >
                {{ toast }}
            </div>
        </Transition>
    </div>
</template>
