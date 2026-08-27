<script lang="ts">
    import { theme } from '../stores/theme';
</script>

<button class="theme-toggle" onclick={() => theme.toggle()} title="Toggle theme">
    {#if $theme === 'dark'}
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
            <circle cx="12" cy="12" r="5"/>
            <path d="M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42"/>
        </svg>
    {:else}
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
            <path d="M21 12.79A9 9 0 1111.21 3 7 7 0 0021 12.79z"/>
        </svg>
    {/if}
</button>

<style>
    .theme-toggle {
        width: 32px;
        height: 32px;
        background: var(--color-glass-4);
        border: 1px solid var(--color-glass-border);
        border-radius: 8px;
        color: var(--color-text-secondary);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s ease;
    }

    .theme-toggle:hover {
        background: var(--color-glass-5);
        color: var(--color-text-primary);
        border-color: var(--color-glass-border-light);
    }

    .theme-toggle svg {
        width: 18px;
        height: 18px;
    }
</style>
