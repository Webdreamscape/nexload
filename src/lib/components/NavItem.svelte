<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        active?: boolean;
        badge?: number;
        badgeSecondary?: boolean;
        onclick?: () => void;
        icon: Snippet;
        children: Snippet;
    }

    let { active = false, badge, badgeSecondary = false, onclick, icon, children }: Props = $props();
</script>

<button
    class="nav-item"
    class:active
    {onclick}
>
    <span class="nav-icon">
        {@render icon()}
    </span>
    <span class="nav-text">
        {@render children()}
    </span>
    {#if badge !== undefined && badge > 0}
        <span class="nav-badge" class:secondary={badgeSecondary}>{badge}</span>
    {/if}
</button>

<style>
    .nav-item {
        display: flex;
        align-items: center;
        gap: 10px;
        padding: 10px 12px;
        border: none;
        background: transparent;
        border-radius: 10px;
        color: var(--color-text-secondary);
        font-size: 13px;
        font-weight: 500;
        cursor: pointer;
        transition: all 0.15s ease;
        text-align: left;
        width: 100%;
    }

    .nav-icon {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 18px;
        height: 18px;
        flex-shrink: 0;
    }

    .nav-icon :global(svg) {
        width: 18px;
        height: 18px;
    }

    .nav-text {
        flex: 1;
    }

    .nav-item:hover {
        background: var(--color-glass-hover);
        color: var(--color-text-primary);
    }

    .nav-item.active {
        background: var(--color-nav-active);
        color: var(--color-text-primary);
    }

    .nav-badge {
        margin-left: auto;
        padding: 2px 8px;
        background: var(--color-accent);
        color: white;
        font-size: 11px;
        font-weight: 600;
        border-radius: 10px;
    }

    .nav-badge.secondary {
        background: var(--color-glass-4);
        color: var(--color-text-secondary);
    }
</style>
