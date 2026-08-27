<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { HTMLButtonAttributes } from 'svelte/elements';

    interface Props extends HTMLButtonAttributes {
        variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
        size?: 'sm' | 'md' | 'lg';
        loading?: boolean;
        icon?: Snippet;
        children?: Snippet;
    }

    let {
        variant = 'secondary',
        size = 'md',
        loading = false,
        icon,
        children,
        disabled,
        ...rest
    }: Props = $props();
</script>

<button
    class="btn btn-{variant} btn-{size}"
    disabled={disabled || loading}
    {...rest}
>
    {#if loading}
        <span class="spinner"></span>
    {:else if icon}
        <span class="btn-icon">
            {@render icon()}
        </span>
    {/if}
    {#if children}
        <span class="btn-text">
            {@render children()}
        </span>
    {/if}
</button>

<style>
    .btn {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        gap: 6px;
        font-family: inherit;
        font-weight: 500;
        border-radius: 8px;
        border: none;
        cursor: pointer;
        transition: all 0.15s ease;
        user-select: none;
    }

    .btn:disabled {
        opacity: 0.5;
        cursor: not-allowed;
    }

    /* Sizes */
    .btn-sm {
        padding: 6px 12px;
        font-size: 12px;
    }

    .btn-md {
        padding: 8px 16px;
        font-size: 13px;
    }

    .btn-lg {
        padding: 12px 20px;
        font-size: 14px;
    }

    /* Variants */
    .btn-primary {
        background: var(--color-accent);
        color: white;
    }

    .btn-primary:hover:not(:disabled) {
        background: var(--color-accent-hover);
        box-shadow: 0 4px 16px var(--color-accent-glow);
    }

    .btn-secondary {
        background: var(--color-glass-4);
        color: var(--color-text-primary);
        border: 1px solid var(--color-glass-border-light);
    }

    .btn-secondary:hover:not(:disabled) {
        background: var(--color-glass-5);
        border-color: var(--color-glass-border-active);
    }

    .btn-ghost {
        background: transparent;
        color: var(--color-text-secondary);
    }

    .btn-ghost:hover:not(:disabled) {
        background: var(--color-glass-4);
        color: var(--color-text-primary);
    }

    .btn-danger {
        background: var(--color-error-dim);
        color: var(--color-error);
    }

    .btn-danger:hover:not(:disabled) {
        background: var(--color-error);
        color: white;
    }

    .btn-icon {
        display: flex;
        align-items: center;
        justify-content: center;
    }

    .btn-icon :global(svg) {
        width: 16px;
        height: 16px;
    }

    .spinner {
        width: 16px;
        height: 16px;
        border: 2px solid rgba(255,255,255,0.3);
        border-top-color: white;
        border-radius: 50%;
        animation: spin 0.8s linear infinite;
    }

    @keyframes spin {
        to { transform: rotate(360deg); }
    }
</style>
