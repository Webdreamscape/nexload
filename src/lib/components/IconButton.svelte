<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { HTMLButtonAttributes } from 'svelte/elements';

    interface Props extends HTMLButtonAttributes {
        variant?: 'default' | 'danger';
        size?: 'sm' | 'md';
        icon: Snippet;
    }

    let { variant = 'default', size = 'md', icon, ...rest }: Props = $props();
</script>

<button class="icon-btn icon-btn-{variant} icon-btn-{size}" {...rest}>
    {@render icon()}
</button>

<style>
    .icon-btn {
        background: var(--color-glass-4);
        border: none;
        border-radius: 8px;
        color: var(--color-text-secondary);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s ease;
    }

    .icon-btn-sm {
        width: 28px;
        height: 28px;
    }

    .icon-btn-md {
        width: 32px;
        height: 32px;
    }

    .icon-btn :global(svg) {
        width: 14px;
        height: 14px;
    }

    .icon-btn:hover {
        background: var(--color-glass-5);
        color: var(--color-text-primary);
    }

    .icon-btn-danger:hover {
        background: var(--color-error-dim);
        color: var(--color-error);
    }
</style>
