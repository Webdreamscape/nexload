<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        value: string | number;
        label: string;
        variant?: 'default' | 'active' | 'completed';
        pulse?: boolean;
        icon: Snippet;
    }

    let { value, label, variant = 'default', pulse = false, icon }: Props = $props();
</script>

<div class="stat-card {variant}">
    <div class="stat-icon" class:pulse-active={pulse}>
        {@render icon()}
    </div>
    <div class="stat-content">
        <span class="stat-value">{value}</span>
        <span class="stat-label">{label}</span>
    </div>
</div>

<style>
    .stat-card {
        background: var(--color-glass-3);
        backdrop-filter: blur(20px);
        -webkit-backdrop-filter: blur(20px);
        border: 1px solid var(--color-glass-border);
        border-radius: 16px;
        padding: 20px;
        display: flex;
        align-items: center;
        gap: 16px;
        transition: all 0.2s ease;
    }

    .stat-card:hover {
        background: var(--color-glass-hover);
        border-color: var(--color-glass-border-light);
        transform: translateY(-2px);
    }

    .stat-card.active .stat-icon {
        background: var(--color-accent-dim);
        color: var(--color-accent);
    }

    .stat-card.completed .stat-icon {
        background: var(--color-success-dim);
        color: var(--color-success);
    }

    .stat-icon {
        width: 44px;
        height: 44px;
        background: var(--color-glass-4);
        border-radius: 12px;
        display: flex;
        align-items: center;
        justify-content: center;
        color: var(--color-text-secondary);
    }

    .stat-icon :global(svg) {
        width: 22px;
        height: 22px;
    }

    .stat-content {
        display: flex;
        flex-direction: column;
    }

    .stat-value {
        font-size: 24px;
        font-weight: 600;
        color: var(--color-text-primary);
        line-height: 1.2;
        letter-spacing: -0.5px;
    }

    .stat-label {
        font-size: 12px;
        color: var(--color-text-tertiary);
        margin-top: 2px;
    }

    @keyframes pulse-glow {
        0%, 100% { opacity: 0.6; }
        50% { opacity: 1; }
    }

    .pulse-active {
        animation: pulse-glow 2s ease-in-out infinite;
    }
</style>
