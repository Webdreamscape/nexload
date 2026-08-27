<script lang="ts">
    import type { Download } from '../../types/download';
    import IconButton from './IconButton.svelte';

    interface Props {
        download: Download;
        onTogglePause: () => void;
        onCancel: () => void;
    }

    let { download, onTogglePause, onCancel }: Props = $props();

    function formatBytes(bytes: number): string {
        if (bytes === 0) return "0 B";
        const k = 1024;
        const sizes = ["B", "KB", "MB", "GB", "TB"];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
    }

    function formatSpeed(bytesPerSecond: number): string {
        return formatBytes(bytesPerSecond) + "/s";
    }

    function formatETA(downloaded: number, total: number, speed: number): string {
        if (speed === 0 || total === 0) return "--:--";
        const remaining = total - downloaded;
        const seconds = Math.ceil(remaining / speed);
        const hours = Math.floor(seconds / 3600);
        const minutes = Math.floor((seconds % 3600) / 60);
        const secs = seconds % 60;
        if (hours > 0) {
            return `${hours.toString().padStart(2, "0")}:${minutes.toString().padStart(2, "0")}:${secs.toString().padStart(2, "0")}`;
        }
        return `${minutes.toString().padStart(2, "0")}:${secs.toString().padStart(2, "0")}`;
    }

    let progress = $derived(
        download.total_size === 0 ? 0 : Math.round((download.downloaded_size / download.total_size) * 100)
    );
    let isPaused = $derived(download.status === "Paused");
    let isQueued = $derived(download.status === "Queued");
</script>

<div class="download-card" class:paused={isPaused} class:queued={isQueued}>
    <div class="download-header">
        <div class="download-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                <path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z"/>
                <polyline points="14,2 14,8 20,8"/>
            </svg>
        </div>
        <div class="download-info">
            <div class="download-name-row">
                <h3 class="download-name">{download.file_name}</h3>
                {#if isQueued}
                    <span class="status-badge queued">Queued</span>
                {/if}
            </div>
            <p class="download-url">{download.url}</p>
        </div>
        <div class="download-actions">
            <IconButton onclick={onTogglePause} title={isPaused ? "Resume" : "Pause"}>
                {#snippet icon()}
                    {#if isPaused}
                        <svg viewBox="0 0 24 24" fill="currentColor">
                            <path d="M8 5v14l11-7z"/>
                        </svg>
                    {:else}
                        <svg viewBox="0 0 24 24" fill="currentColor">
                            <rect x="6" y="4" width="4" height="16" rx="1"/>
                            <rect x="14" y="4" width="4" height="16" rx="1"/>
                        </svg>
                    {/if}
                {/snippet}
            </IconButton>
            <IconButton variant="danger" onclick={onCancel} title="Cancel">
                {#snippet icon()}
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <path d="M18 6L6 18M6 6l12 12"/>
                    </svg>
                {/snippet}
            </IconButton>
            <IconButton title="More">
                {#snippet icon()}
                    <svg viewBox="0 0 24 24" fill="currentColor">
                        <circle cx="12" cy="6" r="1.5"/>
                        <circle cx="12" cy="12" r="1.5"/>
                        <circle cx="12" cy="18" r="1.5"/>
                    </svg>
                {/snippet}
            </IconButton>
        </div>
    </div>

    <div class="download-progress">
        <div class="progress-bar">
            <div
                class="progress-fill"
                class:paused={isPaused}
                style="width: {progress}%"
            >
                {#if download.status === "Downloading"}
                    <div class="progress-shimmer"></div>
                {/if}
            </div>
        </div>
        <span class="progress-text">{progress}%</span>
    </div>

    <div class="download-stats">
        <div class="stat">
            <span class="stat-icon-small">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                    <path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4M7 10l5 5 5-5M12 15V3"/>
                </svg>
            </span>
            {formatBytes(download.downloaded_size)} / {formatBytes(download.total_size)}
        </div>
        <div class="stat">
            <span class="stat-icon-small">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                    <path d="M13 17l5-5-5-5M6 17l5-5-5-5"/>
                </svg>
            </span>
            {formatSpeed(download.speed)}
        </div>
        <div class="stat">
            <span class="stat-icon-small">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                    <circle cx="12" cy="12" r="10"/>
                    <polyline points="12,6 12,12 16,14"/>
                </svg>
            </span>
            ETA {formatETA(download.downloaded_size, download.total_size, download.speed)}
        </div>
        <div class="stat connections">
            <span class="stat-icon-small">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                    <path d="M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2z"/>
                    <polyline points="22,6 12,13 2,6"/>
                </svg>
            </span>
            8 connections
        </div>
    </div>
</div>

<style>
    .download-card {
        background: var(--color-glass-3);
        backdrop-filter: blur(20px);
        -webkit-backdrop-filter: blur(20px);
        border: 1px solid var(--color-glass-border);
        border-radius: 16px;
        padding: 20px;
        transition: all 0.2s ease;
    }

    .download-card:hover {
        border-color: var(--color-glass-border-light);
        box-shadow: var(--shadow-card);
    }

    .download-card.paused {
        opacity: 0.75;
    }

    .download-card.queued {
        border-color: var(--color-glass-border);
        opacity: 0.9;
    }

    .download-name-row {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .status-badge {
        font-size: 10px;
        font-weight: 600;
        padding: 2px 8px;
        border-radius: 4px;
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .status-badge.queued {
        background: var(--color-glass-4);
        color: var(--color-text-secondary);
    }

    .download-header {
        display: flex;
        align-items: flex-start;
        gap: 14px;
        margin-bottom: 16px;
    }

    .download-icon {
        width: 40px;
        height: 40px;
        background: var(--color-glass-4);
        border-radius: 10px;
        display: flex;
        align-items: center;
        justify-content: center;
        color: var(--color-text-secondary);
        flex-shrink: 0;
    }

    .download-icon svg {
        width: 20px;
        height: 20px;
    }

    .download-info {
        flex: 1;
        min-width: 0;
    }

    .download-name {
        font-size: 14px;
        font-weight: 600;
        color: var(--color-text-primary);
        margin: 0 0 4px 0;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .download-url {
        font-size: 11px;
        color: var(--color-text-tertiary);
        margin: 0;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        font-family: var(--font-mono);
    }

    .download-actions {
        display: flex;
        gap: 4px;
    }

    .download-progress {
        display: flex;
        align-items: center;
        gap: 12px;
        margin-bottom: 14px;
    }

    .progress-bar {
        flex: 1;
        height: 6px;
        background: var(--color-glass-4);
        border-radius: 3px;
        overflow: hidden;
    }

    .progress-fill {
        height: 100%;
        background: linear-gradient(90deg, var(--color-accent) 0%, #5856D6 100%);
        border-radius: 3px;
        position: relative;
        transition: width 0.3s ease;
    }

    .progress-fill.paused {
        background: var(--color-warning);
    }

    .progress-shimmer {
        position: absolute;
        top: 0;
        left: 0;
        right: 0;
        bottom: 0;
        background: linear-gradient(90deg, transparent 0%, rgba(255,255,255,0.2) 50%, transparent 100%);
        background-size: 200% 100%;
        animation: shimmer 1.5s ease-in-out infinite;
    }

    @keyframes shimmer {
        0% { background-position: -200% 0; }
        100% { background-position: 200% 0; }
    }

    .progress-text {
        font-size: 13px;
        font-weight: 600;
        color: var(--color-text-primary);
        min-width: 40px;
        text-align: right;
    }

    .download-stats {
        display: flex;
        gap: 20px;
        flex-wrap: wrap;
    }

    .download-stats .stat {
        display: flex;
        align-items: center;
        gap: 6px;
        font-size: 12px;
        color: var(--color-text-secondary);
    }

    .stat-icon-small {
        display: flex;
        color: var(--color-text-tertiary);
    }

    .stat-icon-small svg {
        width: 14px;
        height: 14px;
    }

    .download-stats .stat.connections {
        margin-left: auto;
        color: var(--color-text-tertiary);
    }
</style>
