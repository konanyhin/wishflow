<script setup lang="ts">
import { computed, nextTick, watch } from 'vue';

const props = defineProps<{
    invalid?: boolean;
}>();

const emit = defineEmits<{ complete: [] }>();

const LENGTH = 6;

const code = defineModel<string>({
    default: '',
    set: (value) => value.replace(/\D/g, '').slice(0, LENGTH),
});

const activeIndex = computed(() => Math.min(code.value.length, LENGTH - 1));

watch(code, (value) => {
    if (value.length === LENGTH) emit('complete');
});

function syncInput(event: Event) {
    const input = event.target as HTMLInputElement;
    nextTick(() => {
        if (input.value !== code.value) input.value = code.value;
    });
}

// The boxes only show typing at the end, so keep the caret there unless everything is selected.
function keepCaretAtEnd(event: Event) {
    const input = event.target as HTMLInputElement;
    const end = input.value.length;
    const allSelected = input.selectionStart === 0 && input.selectionEnd === end;
    if (!allSelected && input.selectionStart !== end) input.setSelectionRange(end, end);
}
</script>

<!-- Six boxes drawn over one real input: password managers and phones don't reliably suggest codes for split inputs.
     The name matters too: Firefox hides `one-time-code` from Bitwarden, which then goes by the name. -->
<template>
    <div class="group relative inline-flex items-center gap-1.5">
        <template v-for="index in LENGTH" :key="index">
            <span
                aria-hidden="true"
                class="flex size-9 items-center justify-center rounded-lg bg-default text-base/5 ring ring-inset md:text-sm"
                :class="[
                    code[index - 1] ? 'text-highlighted' : 'text-dimmed',
                    props.invalid ? 'ring-error outline-error/25' : 'ring-accented outline-primary/25',
                    index - 1 === activeIndex && [
                        'group-focus-within:outline-3',
                        !props.invalid && 'group-focus-within:ring-primary',
                    ],
                ]"
            >
                <template v-if="code[index - 1]">{{ code[index - 1] }}</template>
                <template v-else>
                    <span :class="index - 1 === activeIndex && 'group-focus-within:hidden'">○</span>
                    <span
                        v-if="index - 1 === activeIndex"
                        class="hidden h-5 w-px animate-caret bg-inverted group-focus-within:block"
                    />
                </template>
            </span>
            <span v-if="index === LENGTH / 2" aria-hidden="true" class="text-dimmed">•</span>
        </template>

        <UInput
            v-model="code"
            type="text"
            inputmode="numeric"
            autocomplete="one-time-code"
            name="totp"
            variant="none"
            :highlight="false"
            class="absolute inset-0"
            :ui="{ base: 'size-full text-transparent caret-transparent selection:bg-transparent' }"
            required
            autofocus
            @input="syncInput"
            @select="keepCaretAtEnd"
            @click="keepCaretAtEnd"
        />
    </div>
</template>
