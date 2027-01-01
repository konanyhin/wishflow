import '../css/app.css';

import { createInertiaApp } from '@inertiajs/vue3';
import ui from '@nuxt/ui/vue-plugin';
import { createApp, h, type DefineComponent } from 'vue';
import RootLayout from './layouts/RootLayout.vue';

void createInertiaApp({
    title: (title) => (title ? (title.includes('Wishflow') ? title : `${title} — Wishflow`) : 'Wishflow'),
    resolve: (name) => {
        const pages = import.meta.glob<DefineComponent>('./pages/**/*.vue', { eager: true });
        const page = pages[`./pages/${name}.vue`];
        if (!page) {
            throw new Error(`Inertia page not found: ${name}`);
        }
        return page;
    },
    setup({ el, App, props, plugin }) {
        // Mounted once, above the pages: a toaster inside a page would replay its toasts on every visit.
        createApp({ render: () => h(RootLayout, () => h(App, props)) })
            .use(plugin)
            .use(ui)
            .mount(el);
    },
});
