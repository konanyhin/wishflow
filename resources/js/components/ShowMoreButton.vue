<script setup lang="ts">
import { disclosureButton } from '@/lib/ui';

const expanded = defineModel<boolean>({ required: true });

const props = defineProps<{
    hiddenCount: number;
}>();
</script>

<template>
    <div v-if="props.hiddenCount > 0" class="mt-4 flex justify-center border-t border-default pt-4">
        <UButton
            v-bind="disclosureButton"
            variant="ghost"
            color="neutral"
            trailing-icon="i-lucide-chevron-down"
            :aria-expanded="expanded"
            :label="expanded ? 'Show Less' : `Show ${props.hiddenCount} More`"
            @click="expanded = !expanded"
        />
    </div>
</template>
