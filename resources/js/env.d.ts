declare module '*.vue' {
    import type { DefineComponent } from 'vue';

    const component: DefineComponent;
    export default component;
}

interface TelegramWebApp {
    initData: string;
    colorScheme: 'light' | 'dark';
    ready(): void;
    expand(): void;
    openLink(url: string): void;
    HapticFeedback?: {
        notificationOccurred(type: 'error' | 'success' | 'warning'): void;
    };
}

interface Window {
    Telegram?: {
        WebApp?: TelegramWebApp;
    };
}
