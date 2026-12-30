import inertia from '@inertiajs/vite';
import ui from '@nuxt/ui/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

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
            ui: {
                colors: {
                    primary: 'emerald',
                    neutral: 'zinc',
                },
                card: {
                    slots: {
                        root: 'rounded-xl overflow-hidden',
                    },
                    variants: {
                        variant: {
                            outline: {
                                root: 'bg-default ring ring-default divide-y divide-default shadow-xs',
                            },
                            subtle: {
                                root: 'bg-default ring ring-default divide-y divide-default shadow-xs',
                            },
                        },
                    },
                },
                pageCard: {
                    slots: {
                        root: 'relative flex rounded-xl',
                    },
                    variants: {
                        variant: {
                            outline: {
                                root: 'bg-default ring ring-default shadow-xs',
                                description: 'text-muted',
                            },
                            subtle: {
                                root: 'bg-default ring ring-default shadow-xs',
                                description: 'text-muted',
                            },
                        },
                    },
                },
                pageCTA: {
                    slots: {
                        root: 'relative isolate rounded-2xl overflow-hidden',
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
                },
                input: {
                    slots: {
                        base: 'rounded-lg',
                    },
                },
                select: {
                    slots: {
                        base: 'rounded-lg',
                        content: 'rounded-xl',
                    },
                },
                selectMenu: {
                    slots: {
                        base: 'rounded-lg',
                        content: 'rounded-xl',
                    },
                },
                textarea: {
                    slots: {
                        base: 'rounded-lg',
                    },
                },
                modal: {
                    variants: {
                        fullscreen: {
                            false: {
                                content: 'w-[calc(100vw-2rem)] max-w-lg rounded-xl shadow-lg ring ring-default',
                            },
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
