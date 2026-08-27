<script lang="ts">
    import type { HTMLInputAttributes } from 'svelte/elements';

    interface Props extends HTMLInputAttributes {
        label?: string;
        optional?: boolean;
        error?: string;
    }

    let { label, optional = false, error, value = $bindable(), ...rest }: Props = $props();
</script>

<div class="form-group">
    {#if label}
        <label class="form-label">
            {label}
            {#if optional}
                <span class="optional">(optional)</span>
            {/if}
        </label>
    {/if}
    <input
        class="form-input"
        class:has-error={error}
        bind:value
        {...rest}
    />
    {#if error}
        <span class="form-error-text">{error}</span>
    {/if}
</div>

<style>
    .form-group {
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .form-label {
        font-size: 12px;
        font-weight: 500;
        color: var(--color-text-secondary);
    }

    .form-label .optional {
        color: var(--color-text-tertiary);
        font-weight: 400;
    }

    .form-input {
        width: 100%;
        background: var(--color-input-bg);
        border: 1px solid var(--color-glass-border);
        border-radius: 10px;
        padding: 12px 14px;
        font-size: 14px;
        color: var(--color-text-primary);
        transition: all 0.15s ease;
        font-family: inherit;
    }

    .form-input:focus {
        outline: none;
        border-color: var(--color-accent);
        box-shadow: 0 0 0 3px var(--color-accent-dim);
    }

    .form-input::placeholder {
        color: var(--color-text-tertiary);
    }

    .form-input.has-error {
        border-color: var(--color-error);
    }

    .form-error-text {
        font-size: 12px;
        color: var(--color-error);
    }
</style>
