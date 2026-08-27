<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        title: string;
        onclose: () => void;
        children: Snippet;
        footer?: Snippet;
    }

    let { title, onclose, children, footer }: Props = $props();

    function handleOverlayClick(e: MouseEvent) {
        if (e.target === e.currentTarget) {
            onclose();
        }
    }

    function handleKeydown(e: KeyboardEvent) {
        if (e.key === 'Escape') {
            onclose();
        }
    }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="modal-overlay" onclick={handleOverlayClick} role="dialog" aria-modal="true">
    <div class="modal">
        <div class="modal-header">
            <h2>{title}</h2>
            <button class="modal-close" onclick={onclose} aria-label="Close">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M18 6L6 18M6 6l12 12"/>
                </svg>
            </button>
        </div>

        <div class="modal-body">
            {@render children()}
        </div>

        {#if footer}
            <div class="modal-footer">
                {@render footer()}
            </div>
        {/if}
    </div>
</div>

<style>
    .modal-overlay {
        position: fixed;
        top: 0;
        left: 0;
        right: 0;
        bottom: 0;
        background: var(--color-overlay);
        backdrop-filter: blur(8px);
        -webkit-backdrop-filter: blur(8px);
        display: flex;
        align-items: center;
        justify-content: center;
        z-index: 1000;
        animation: fadeIn 0.15s ease;
    }

    @keyframes fadeIn {
        from { opacity: 0; }
        to { opacity: 1; }
    }

    .modal {
        width: 520px;
        max-width: 90vw;
        max-height: 90vh;
        background: var(--color-modal-bg);
        backdrop-filter: blur(64px) saturate(200%);
        -webkit-backdrop-filter: blur(64px) saturate(200%);
        border: 1px solid var(--color-glass-border-light);
        border-radius: 20px;
        box-shadow: var(--shadow-elevated);
        animation: slideUp 0.2s ease;
        display: flex;
        flex-direction: column;
    }

    @keyframes slideUp {
        from {
            opacity: 0;
            transform: translateY(20px) scale(0.98);
        }
        to {
            opacity: 1;
            transform: translateY(0) scale(1);
        }
    }

    .modal-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 20px 24px;
        border-bottom: 1px solid var(--color-glass-border);
        flex-shrink: 0;
    }

    .modal-header h2 {
        font-size: 17px;
        font-weight: 600;
        color: var(--color-text-primary);
        margin: 0;
    }

    .modal-close {
        width: 28px;
        height: 28px;
        background: var(--color-glass-4);
        border: none;
        border-radius: 7px;
        color: var(--color-text-secondary);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s ease;
    }

    .modal-close svg {
        width: 14px;
        height: 14px;
    }

    .modal-close:hover {
        background: var(--color-glass-5);
        color: var(--color-text-primary);
    }

    .modal-body {
        padding: 24px;
        overflow-y: auto;
        flex: 1;
    }

    .modal-footer {
        display: flex;
        justify-content: flex-end;
        gap: 10px;
        padding: 16px 24px;
        border-top: 1px solid var(--color-glass-border);
        flex-shrink: 0;
    }
</style>
