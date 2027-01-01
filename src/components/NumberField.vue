<script setup lang="ts">
/**
 * Field for a positive whole number.
 *
 * Only digits can be typed or pasted: no minus sign, decimal point or letter.
 * When the user leaves the field, the value is brought back between `min` and `max`.
 */
const props = defineProps<{
    label: string;
    /** Keeps the label for screen readers only, when a visible text already explains the field. */
    hideLabel?: boolean;
    min: number;
    max: number;
}>();

const model = defineModel<number>({ required: true });

/** Refuses a keystroke (or a drop) that contains anything other than digits. */
function onBeforeInput(event: InputEvent) {
    const isPaste = event.inputType === 'insertFromPaste';
    if (!isPaste && event.data && /\D/.test(event.data)) {
        event.preventDefault();
    }
}

/** Keeps only the digits of a pasted text: "-15 min" becomes "15". */
function onPaste(event: ClipboardEvent) {
    event.preventDefault();
    const digits = (event.clipboardData?.getData('text') ?? '').replace(/\D/g, '');
    if (!digits) return;
    (event.target as HTMLInputElement).value = digits;
    commit(event);
}

function commit(event: Event) {
    const input = event.target as HTMLInputElement;
    const typed = Number.parseInt(input.value, 10);

    // An empty field goes back to the previous value.
    if (!Number.isNaN(typed)) {
        model.value = Math.min(props.max, Math.max(props.min, typed));
    }

    // Vue does not redraw the field when the corrected value equals the previous
    // one (typing 999 when 60 was already set), so the text is updated by hand.
    input.value = String(model.value);
}
</script>

<template>
    <label class="block">
        <span :class="hideLabel ? 'sr-only' : 'mb-1.5 block text-xs text-muted'">{{ label }}</span>
        <input
            class="input px-2.5 py-2"
            type="number"
            inputmode="numeric"
            step="1"
            :min="min"
            :max="max"
            :value="model"
            @beforeinput="onBeforeInput($event as InputEvent)"
            @paste="onPaste"
            @change="commit"
        />
    </label>
</template>
