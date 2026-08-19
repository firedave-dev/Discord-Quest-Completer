<script setup lang="ts">
import { useTemplateRef, watch } from 'vue';

const props = defineProps<{
    /** Contrôle l'ouverture de la boîte de dialogue. */
    open: boolean;
    title: string;
}>();

const emit = defineEmits<{
    close: [];
}>();

const dialogRef = useTemplateRef<HTMLDialogElement>('dialogRef');

watch(() => props.open, (isOpen) => {
    const dialog = dialogRef.value;
    if (!dialog) return;

    if (isOpen && !dialog.open) {
        dialog.showModal();
    } else if (!isOpen && dialog.open) {
        dialog.close();
    }
});
</script>

<template>
    <!-- `cancel` couvre la fermeture au clavier (Échap) pour garder l'état synchronisé. -->
    <dialog ref="dialogRef" class="app-dialog" @cancel.prevent="emit('close')" @close="emit('close')">
        <div class="w-[min(30rem,calc(100vw-3rem))] overflow-hidden rounded-app border border-line bg-panel text-fg">
            <header class="border-b border-line px-5 py-4">
                <h2 class="text-base font-semibold">{{ title }}</h2>
            </header>

            <div class="space-y-3 px-5 py-4 text-sm leading-relaxed text-muted">
                <slot />
            </div>

            <footer class="flex justify-end gap-2 border-t border-line bg-panel-soft px-5 py-3">
                <slot name="actions" />
            </footer>
        </div>
    </dialog>
</template>

<style scoped>
@reference "../theme/style.css";

.app-dialog {
    @apply m-auto bg-transparent p-0 text-fg;
}

.app-dialog::backdrop {
    @apply bg-black/60 backdrop-blur-[2px];
}
</style>
