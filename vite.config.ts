import inertia from '@inertiajs/vite';
import ui from '@nuxt/ui/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

// The light theme's warning colour is dark enough for text, but turns brown as a tint.
const amberTint = 'not-dark:bg-warning-500/15 not-dark:ring-warning-500/40';

export default defineConfig(({ isSsrBuild }) => ({
    lint: {
        ignorePatterns: [
            'public/**',
            'bootstrap/ssr/**',
            'storage/**',
            'target/**',
            'auto-imports.d.ts',
            'components.d.ts',
            '.agents/**',
            'skills-lock.json',
        ],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: [
            '**/*.md',
            'resources/views/**',
            'auto-imports.d.ts',
            'components.d.ts',
            '.agents/**',
            'skills-lock.json',
        ],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        inertia(),
        vue(),
        ui({
            router: 'inertia',
            // Ship icons with the app so that it works without reaching the Iconify API.
            icon: {
                clientBundle: {
                    scan: { globInclude: ['resources/js/**/*.{vue,ts}'] },
                },
            },
            ui: {
                colors: {
                    primary: 'emerald',
                    neutral: 'zinc',
                },
                // Surfaces: `outline` is a raised card, `subtle` is an inset panel inside a card.
                card: {
                    slots: {
                        root: 'rounded-xl',
                        title: 'text-lg',
                        footer: 'flex flex-wrap items-center justify-end gap-2',
                    },
                    variants: {
                        variant: {
                            outline: { root: 'shadow-xs' },
                            subtle: {
                                // A light tint, so primary text on a soft primary fill keeps AA contrast.
                                root: 'rounded-lg bg-elevated/25',
                                header: 'sm:px-4',
                                title: 'text-base',
                                body: 'sm:p-4',
                                footer: 'sm:px-4',
                            },
                        },
                    },
                },
                pageCard: {
                    slots: {
                        root: 'rounded-xl',
                        description: 'text-sm',
                    },
                    variants: {
                        variant: {
                            outline: { root: 'shadow-xs' },
                        },
                    },
                },
                pageFeature: {
                    slots: { description: 'text-sm' },
                },
                // In-app page header: title and description on the left, page controls on the right.
                pageHeader: {
                    slots: {
                        root: 'border-b-0 py-0',
                        container: 'grid sm:grid-cols-[minmax(0,1fr)_auto] sm:items-center gap-x-4',
                        title: 'text-xl sm:text-xl font-semibold tracking-tight',
                        description: 'text-sm sm:col-start-1',
                    },
                    variants: {
                        title: {
                            true: { description: 'mt-1' },
                        },
                    },
                },
                empty: {
                    slots: { root: 'rounded-xl' },
                    variants: {
                        variant: {
                            outline: { root: 'shadow-xs py-12 sm:py-12 lg:py-12' },
                            naked: { root: 'px-0 py-6 sm:px-0 sm:py-6 lg:px-0 lg:py-6' },
                        },
                    },
                },
                tabs: {
                    variants: {
                        size: {
                            // The tabs stand alone, so they are taller than a button: a 32px pill on a 40px track.
                            md: { trigger: 'px-4 py-1.5', leadingIcon: 'size-4' },
                        },
                    },
                },
                pageHero: {
                    slots: {
                        container: 'py-16 sm:py-20 lg:py-24',
                        title: 'text-4xl sm:text-6xl',
                        links: 'gap-3',
                    },
                },
                pageSection: {
                    slots: { container: 'py-12 sm:py-16 lg:py-20' },
                },
                pageCTA: {
                    slots: {
                        root: 'relative isolate rounded-xl overflow-hidden',
                    },
                    variants: {
                        variant: {
                            subtle: {
                                root: 'bg-default ring ring-default shadow-xs',
                                description: 'text-muted',
                            },
                        },
                    },
                },
                button: {
                    slots: {
                        base: 'rounded-lg font-semibold',
                    },
                    variants: {
                        size: {
                            md: { base: 'px-3 py-2 text-sm gap-2' },
                            lg: { base: 'px-3.5 py-2.5 text-sm gap-2' },
                            xl: { base: 'px-4 py-2.5 text-base gap-2' },
                        },
                    },
                    compoundVariants: [
                        // Icon-only buttons are as tall as labelled ones.
                        { size: 'md', square: true, class: 'p-2' },
                        { size: 'lg', square: true, class: 'p-2.5' },
                    ],
                },
                alert: {
                    slots: { description: 'opacity-100' },
                    compoundVariants: [{ color: 'warning', variant: 'subtle', class: { root: amberTint } }],
                },
                avatar: {
                    variants: {
                        color: { warning: { root: 'not-dark:bg-warning-500/15' } },
                        // Initials take up just over a third of the circle. Icons keep their default size.
                        size: {
                            '2xs': { fallback: 'text-[8px]' },
                            xs: { fallback: 'text-[9px]' },
                            sm: { fallback: 'text-[10px]' },
                            md: { fallback: 'text-xs' },
                            lg: { fallback: 'text-sm' },
                            xl: { fallback: 'text-sm' },
                            '2xl': { fallback: 'text-base' },
                            '3xl': { fallback: 'text-lg' },
                        },
                    },
                },
                user: {
                    slots: { wrapper: 'min-w-0', name: 'truncate', description: 'truncate font-normal' },
                },
                pinInput: {
                    slots: { base: 'rounded-lg' },
                    variants: { size: { md: { base: 'size-9' } } },
                },
                badge: {
                    compoundVariants: [{ color: 'warning', variant: 'subtle', class: amberTint }],
                    defaultVariants: {
                        variant: 'subtle',
                    },
                },
                input: {
                    slots: {
                        base: 'rounded-lg',
                    },
                    variants: {
                        size: {
                            md: { base: 'px-3 py-2 text-base/5 gap-2', leading: 'ps-3', trailing: 'pe-3' },
                            lg: { base: 'px-3.5 py-2.5 text-base/5 gap-2', leading: 'ps-3.5', trailing: 'pe-3.5' },
                            xl: { base: 'px-4 py-2.5 text-base gap-2', leading: 'ps-4', trailing: 'pe-4' },
                        },
                    },
                },
                select: {
                    slots: {
                        base: 'rounded-lg',
                        content: 'rounded-xl',
                    },
                    variants: {
                        size: {
                            md: { base: 'px-3 py-2 text-base/5 gap-2', leading: 'ps-3', trailing: 'pe-3' },
                            lg: { base: 'px-3.5 py-2.5 text-base/5 gap-2', leading: 'ps-3.5', trailing: 'pe-3.5' },
                            xl: { base: 'px-4 py-2.5 text-base gap-2', leading: 'ps-4', trailing: 'pe-4' },
                        },
                    },
                },
                selectMenu: {
                    slots: {
                        base: 'rounded-lg',
                        content: 'rounded-xl',
                    },
                    variants: {
                        size: {
                            md: { base: 'px-3 py-2 text-base/5 gap-2', leading: 'ps-3', trailing: 'pe-3' },
                            lg: { base: 'px-3.5 py-2.5 text-base/5 gap-2', leading: 'ps-3.5', trailing: 'pe-3.5' },
                            xl: { base: 'px-4 py-2.5 text-base gap-2', leading: 'ps-4', trailing: 'pe-4' },
                        },
                    },
                },
                textarea: {
                    slots: {
                        base: 'rounded-lg',
                    },
                    variants: {
                        size: {
                            md: { base: 'px-3 py-2 text-base/5 gap-2' },
                            lg: { base: 'px-3.5 py-2.5 text-base/5 gap-2' },
                            xl: { base: 'px-4 py-2.5 text-base gap-2' },
                        },
                    },
                },
                // Every dialog: title and description in the header, actions right-aligned in the footer.
                modal: {
                    slots: {
                        title: 'text-lg pe-8',
                        close: 'top-3 end-2 sm:end-4',
                        footer: 'flex-wrap justify-end gap-2',
                    },
                    variants: {
                        fullscreen: {
                            false: { content: 'rounded-xl' },
                        },
                    },
                },
                slideover: {
                    slots: {
                        title: 'text-lg pe-8',
                        close: 'top-3 end-2 sm:end-4',
                        footer: 'flex-wrap justify-end gap-2',
                    },
                    variants: {
                        side: {
                            right: { content: 'sm:max-w-lg' },
                        },
                        inset: {
                            true: { content: 'rounded-xl' },
                        },
                    },
                },
            },
        }),
        tailwindcss(),
    ]),
    ssr: isSsrBuild ? { noExternal: true } : undefined,
    server: {
        host: 'localhost',
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
}));
