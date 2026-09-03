<script lang="ts">
    import { onMount, onDestroy } from "svelte";
    import {
        createDownload,
        getDownloads,
        pauseDownload as pauseDownloadApi,
        resumeDownload as resumeDownloadApi,
        cancelDownload as cancelDownloadApi,
        onDownloadProgress
    } from "../services/tauriService";
    import type { Download, DownloadStatus, DownloadProgressEvent } from "../types/download";
    import type { UnlistenFn } from "@tauri-apps/api/event";
    import { NavItem, StatCard, Button, Modal, Input, DownloadCard, ThemeToggle } from "$lib/components";
    import { theme } from "$lib/stores/theme";

    // Navigation
    type NavItemType = "dashboard" | "downloads" | "queue" | "torrents" | "history" | "scheduler" | "settings" | "about";
    let activeNav = $state<NavItemType>("dashboard");

    // Modal State
    let showAddModal = $state(false);
    let showSearchModal = $state(false);

    // Add Download Form
    let downloadUrl = $state("");
    let downloadFileName = $state("");
    let downloadDestination = $state("~/Downloads");
    let downloadConnections = $state(8);
    let autoStart = $state(true);
    let isAdding = $state(false);
    let addError = $state("");

    // Search
    let searchQuery = $state("");

    // Downloads state - initialized from backend
    let downloads = $state<Download[]>([]);
    let isLoading = $state(true);

    // Real-time progress event subscription
    let unlistenProgress: UnlistenFn | null = null;

    function applyProgressEvent(event: DownloadProgressEvent): void {
        const idx = downloads.findIndex(d => d.id === event.id);
        if (idx === -1) return;
        downloads[idx] = {
            ...downloads[idx],
            downloaded_size: event.downloaded_size,
            total_size: event.total_size,
            speed: event.speed,
            status: event.status,
        };
    }

    // Load downloads from backend on mount
    onMount(async () => {
        try {
            downloads = await getDownloads();
        } catch (error) {
            console.error("Failed to load downloads:", error);
        } finally {
            isLoading = false;
        }

        try {
            unlistenProgress = await onDownloadProgress(applyProgressEvent);
        } catch (error) {
            console.error("Failed to subscribe to download progress:", error);
        }
    });

    onDestroy(() => {
        unlistenProgress?.();
    });

    // Computed Stats
    let stats = $derived({
        total: downloads.length,
        active: downloads.filter(d => d.status === "Downloading").length,
        completed: downloads.filter(d => d.status === "Completed").length,
        paused: downloads.filter(d => d.status === "Paused").length,
        queued: downloads.filter(d => d.status === "Queued").length,
        failed: downloads.filter(d => d.status === "Failed").length,
    });

    let activeDownloads = $derived(downloads.filter(d => d.status === "Downloading" || d.status === "Paused" || d.status === "Queued"));
    let totalSpeed = $derived(downloads.reduce((sum, d) => sum + d.speed, 0));

    // Utility Functions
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

    function getStatusColor(status: DownloadStatus): string {
        switch (status) {
            case "Downloading": return "text-accent";
            case "Completed": return "text-success";
            case "Paused": return "text-warning";
            case "Failed": return "text-error";
            case "Queued": return "text-text-tertiary";
            case "Cancelled": return "text-text-tertiary";
            default: return "text-text-secondary";
        }
    }

    async function handleAddDownload(): Promise<void> {
        if (!downloadUrl.trim()) {
            addError = "Please enter a URL";
            return;
        }

        isAdding = true;
        addError = "";

        try {
            const newDownload = await createDownload({
                url: downloadUrl.trim(),
                fileName: downloadFileName.trim() || extractFileName(downloadUrl),
                destination: downloadDestination.trim(),
            });
            downloads = [newDownload, ...downloads];
            closeAddModal();
        } catch (error) {
            addError = String(error);
        } finally {
            isAdding = false;
        }
    }

    function extractFileName(url: string): string {
        try {
            const urlObj = new URL(url);
            const segments = urlObj.pathname.split("/").filter(Boolean);
            return segments[segments.length - 1] || "download";
        } catch {
            return "download";
        }
    }

    function closeAddModal(): void {
        showAddModal = false;
        downloadUrl = "";
        downloadFileName = "";
        downloadDestination = "~/Downloads";
        addError = "";
    }

    async function togglePause(download: Download): Promise<void> {
        try {
            let updatedDownload: Download;
            if (download.status === "Paused") {
                updatedDownload = await resumeDownloadApi(download.id);
            } else {
                updatedDownload = await pauseDownloadApi(download.id);
            }
            const idx = downloads.findIndex(d => d.id === download.id);
            if (idx !== -1) {
                downloads[idx] = updatedDownload;
            }
        } catch (error) {
            console.error("Failed to toggle pause:", error);
        }
    }

    async function handleCancelDownload(download: Download): Promise<void> {
        try {
            await cancelDownloadApi(download.id);
            downloads = downloads.filter(d => d.id !== download.id);
        } catch (error) {
            console.error("Failed to cancel download:", error);
        }
    }

    // Keyboard shortcuts
    function handleKeydown(event: KeyboardEvent): void {
        if ((event.metaKey || event.ctrlKey) && event.key === "n") {
            event.preventDefault();
            showAddModal = true;
        }
        if ((event.metaKey || event.ctrlKey) && event.key === "k") {
            event.preventDefault();
            showSearchModal = true;
        }
        if (event.key === "Escape") {
            showAddModal = false;
            showSearchModal = false;
        }
    }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="app-container">
    <!-- Sidebar -->
    <aside class="sidebar">
        <div class="sidebar-content">
            <!-- Logo -->
            <div class="sidebar-logo">
                <div class="logo-icon">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4M7 10l5 5 5-5M12 15V3"/>
                    </svg>
                </div>
                <span class="logo-text">Nexload</span>
            </div>

            <!-- Primary Navigation -->
            <nav class="sidebar-nav">
                <NavItem active={activeNav === "dashboard"} onclick={() => activeNav = "dashboard"}>
                    {#snippet icon()}
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                            <rect x="3" y="3" width="7" height="7" rx="1.5"/>
                            <rect x="14" y="3" width="7" height="7" rx="1.5"/>
                            <rect x="3" y="14" width="7" height="7" rx="1.5"/>
                            <rect x="14" y="14" width="7" height="7" rx="1.5"/>
                        </svg>
                    {/snippet}
                    Dashboard
                </NavItem>

                <NavItem active={activeNav === "downloads"} onclick={() => activeNav = "downloads"} badge={stats.active}>
                    {#snippet icon()}
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                            <path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4M7 10l5 5 5-5M12 15V3"/>
                        </svg>
                    {/snippet}
                    Downloads
                </NavItem>

                <NavItem active={activeNav === "queue"} onclick={() => activeNav = "queue"} badge={stats.queued} badgeSecondary>
                    {#snippet icon()}
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                            <path d="M4 6h16M4 12h16M4 18h16"/>
                        </svg>
                    {/snippet}
                    Queue
                </NavItem>

                <NavItem active={activeNav === "torrents"} onclick={() => activeNav = "torrents"}>
                    {#snippet icon()}
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                            <circle cx="12" cy="12" r="9"/>
                            <path d="M12 7v5l3 3"/>
                        </svg>
                    {/snippet}
                    Torrents
                </NavItem>

                <NavItem active={activeNav === "history"} onclick={() => activeNav = "history"}>
                    {#snippet icon()}
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                            <circle cx="12" cy="12" r="9"/>
                            <polyline points="12,7 12,12 15,15"/>
                        </svg>
                    {/snippet}
                    History
                </NavItem>

                <NavItem active={activeNav === "scheduler"} onclick={() => activeNav = "scheduler"}>
                    {#snippet icon()}
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                            <rect x="3" y="4" width="18" height="18" rx="2"/>
                            <path d="M16 2v4M8 2v4M3 10h18"/>
                        </svg>
                    {/snippet}
                    Scheduler
                </NavItem>
            </nav>

            <!-- Separator -->
            <div class="sidebar-separator"></div>

            <!-- Secondary Navigation -->
            <nav class="sidebar-nav secondary">
                <NavItem active={activeNav === "settings"} onclick={() => activeNav = "settings"}>
                    {#snippet icon()}
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                            <circle cx="12" cy="12" r="3"/>
                            <path d="M12 1v4M12 19v4M4.22 4.22l2.83 2.83M16.95 16.95l2.83 2.83M1 12h4M19 12h4M4.22 19.78l2.83-2.83M16.95 7.05l2.83-2.83"/>
                        </svg>
                    {/snippet}
                    Settings
                </NavItem>

                <NavItem active={activeNav === "about"} onclick={() => activeNav = "about"}>
                    {#snippet icon()}
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                            <circle cx="12" cy="12" r="10"/>
                            <path d="M12 16v-4M12 8h.01"/>
                        </svg>
                    {/snippet}
                    About
                </NavItem>
            </nav>

            <!-- Speed Indicator -->
            {#if totalSpeed > 0}
                <div class="sidebar-speed">
                    <div class="speed-indicator">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                            <path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4M7 10l5 5 5-5M12 15V3"/>
                        </svg>
                        <span>{formatSpeed(totalSpeed)}</span>
                    </div>
                </div>
            {/if}
        </div>
    </aside>

    <!-- Main Content -->
    <main class="main-content">
        <!-- Header -->
        <header class="content-header">
            <div class="header-title">
                <h1>
                    {#if activeNav === "dashboard"}Dashboard
                    {:else if activeNav === "downloads"}Downloads
                    {:else if activeNav === "queue"}Queue
                    {:else if activeNav === "torrents"}Torrents
                    {:else if activeNav === "history"}History
                    {:else if activeNav === "scheduler"}Scheduler
                    {:else if activeNav === "settings"}Settings
                    {:else}About
                    {/if}
                </h1>
            </div>

            <div class="header-actions">
                <ThemeToggle />

                <button class="header-btn" onclick={() => showSearchModal = true} title="Search (Cmd+K)">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                        <circle cx="11" cy="11" r="8"/>
                        <path d="M21 21l-4.35-4.35"/>
                    </svg>
                </button>

                <Button variant="primary" onclick={() => showAddModal = true}>
                    {#snippet icon()}
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 5v14M5 12h14"/>
                        </svg>
                    {/snippet}
                    Add Download
                </Button>
            </div>
        </header>

        <!-- Content Area -->
        <div class="content-body">
            {#if activeNav === "dashboard"}
                <!-- Dashboard View -->
                <div class="dashboard">
                    <!-- Stats Cards -->
                    <div class="stats-grid">
                        <StatCard value={stats.total} label="Total">
                            {#snippet icon()}
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                                    <path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4M7 10l5 5 5-5M12 15V3"/>
                                </svg>
                            {/snippet}
                        </StatCard>

                        <StatCard value={stats.active} label="Active" variant="active" pulse>
                            {#snippet icon()}
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                                    <path d="M13 17l5-5-5-5M6 17l5-5-5-5"/>
                                </svg>
                            {/snippet}
                        </StatCard>

                        <StatCard value={stats.completed} label="Completed" variant="completed">
                            {#snippet icon()}
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                                    <path d="M20 6L9 17l-5-5"/>
                                </svg>
                            {/snippet}
                        </StatCard>

                        <StatCard value={formatSpeed(totalSpeed)} label="Speed">
                            {#snippet icon()}
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                                    <path d="M13 17l5-5-5-5M6 17l5-5-5-5"/>
                                </svg>
                            {/snippet}
                        </StatCard>
                    </div>

                    <!-- Active Downloads Section -->
                    {#if activeDownloads.length > 0}
                        <section class="dashboard-section">
                            <h2 class="section-title">Downloads</h2>
                            <div class="downloads-list">
                                {#each activeDownloads as download (download.id)}
                                    <DownloadCard
                                        {download}
                                        onTogglePause={() => void togglePause(download)}
                                        onCancel={() => void handleCancelDownload(download)}
                                    />
                                {/each}
                            </div>
                        </section>
                    {:else}
                        <!-- Empty State -->
                        <div class="empty-state">
                            <div class="empty-icon">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1">
                                    <path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4M7 10l5 5 5-5M12 15V3"/>
                                </svg>
                            </div>
                            <h3>No active downloads</h3>
                            <p>Add a URL to start downloading</p>
                            <Button variant="primary" onclick={() => showAddModal = true}>
                                {#snippet icon()}
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                        <path d="M12 5v14M5 12h14"/>
                                    </svg>
                                {/snippet}
                                Add Download
                            </Button>
                        </div>
                    {/if}

                    <!-- Recent Downloads -->
                    {#if downloads.filter(d => d.status === "Completed").length > 0}
                        <section class="dashboard-section">
                            <h2 class="section-title">Recently Completed</h2>
                            <div class="completed-list">
                                {#each downloads.filter(d => d.status === "Completed").slice(0, 5) as download (download.id)}
                                    <div class="completed-item">
                                        <div class="completed-icon">
                                            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                                                <path d="M20 6L9 17l-5-5"/>
                                            </svg>
                                        </div>
                                        <div class="completed-info">
                                            <span class="completed-name">{download.file_name}</span>
                                            <span class="completed-size">{formatBytes(download.total_size)}</span>
                                        </div>
                                        <button class="action-btn-small" title="Open in Finder">
                                            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                                                <path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/>
                                            </svg>
                                        </button>
                                    </div>
                                {/each}
                            </div>
                        </section>
                    {/if}
                </div>

            {:else if activeNav === "settings"}
                <!-- Settings View -->
                <div class="settings-view">
                    <div class="settings-section">
                        <h3 class="settings-section-title">Appearance</h3>
                        <div class="settings-group">
                            <div class="setting-row">
                                <div class="setting-info">
                                    <span class="setting-label">Theme</span>
                                    <span class="setting-description">Choose between light and dark mode</span>
                                </div>
                                <div class="theme-selector">
                                    <button
                                        class="theme-option"
                                        class:active={$theme === 'light'}
                                        onclick={() => theme.set('light')}
                                    >
                                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                                            <circle cx="12" cy="12" r="5"/>
                                            <path d="M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42"/>
                                        </svg>
                                        Light
                                    </button>
                                    <button
                                        class="theme-option"
                                        class:active={$theme === 'dark'}
                                        onclick={() => theme.set('dark')}
                                    >
                                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                                            <path d="M21 12.79A9 9 0 1111.21 3 7 7 0 0021 12.79z"/>
                                        </svg>
                                        Dark
                                    </button>
                                </div>
                            </div>
                        </div>
                    </div>

                    <div class="settings-section">
                        <h3 class="settings-section-title">General</h3>
                        <div class="settings-group">
                            <div class="setting-row">
                                <div class="setting-info">
                                    <span class="setting-label">Default download directory</span>
                                    <span class="setting-description">Where files are saved by default</span>
                                </div>
                                <div class="setting-control">
                                    <input type="text" value="~/Downloads" class="setting-input" />
                                    <Button variant="secondary">Browse</Button>
                                </div>
                            </div>
                            <div class="setting-row">
                                <div class="setting-info">
                                    <span class="setting-label">Start at login</span>
                                    <span class="setting-description">Launch Nexload when you log in</span>
                                </div>
                                <label class="toggle">
                                    <input type="checkbox" />
                                    <span class="toggle-slider"></span>
                                </label>
                            </div>
                            <div class="setting-row">
                                <div class="setting-info">
                                    <span class="setting-label">Minimize to menu bar</span>
                                    <span class="setting-description">Keep Nexload running in the background</span>
                                </div>
                                <label class="toggle">
                                    <input type="checkbox" checked />
                                    <span class="toggle-slider"></span>
                                </label>
                            </div>
                        </div>
                    </div>

                    <div class="settings-section">
                        <h3 class="settings-section-title">Downloads</h3>
                        <div class="settings-group">
                            <div class="setting-row">
                                <div class="setting-info">
                                    <span class="setting-label">Maximum simultaneous downloads</span>
                                    <span class="setting-description">Number of files to download at once</span>
                                </div>
                                <input type="number" value="3" min="1" max="10" class="setting-input small" />
                            </div>
                            <div class="setting-row">
                                <div class="setting-info">
                                    <span class="setting-label">Connections per download</span>
                                    <span class="setting-description">Split downloads into multiple connections</span>
                                </div>
                                <input type="number" value="8" min="1" max="32" class="setting-input small" />
                            </div>
                            <div class="setting-row">
                                <div class="setting-info">
                                    <span class="setting-label">Bandwidth limit</span>
                                    <span class="setting-description">Maximum download speed (0 = unlimited)</span>
                                </div>
                                <div class="setting-control">
                                    <input type="number" value="0" min="0" class="setting-input small" />
                                    <span class="setting-unit">MB/s</span>
                                </div>
                            </div>
                        </div>
                    </div>

                    <div class="settings-section">
                        <h3 class="settings-section-title">Network</h3>
                        <div class="settings-group">
                            <div class="setting-row">
                                <div class="setting-info">
                                    <span class="setting-label">Connection timeout</span>
                                    <span class="setting-description">Time to wait for connection</span>
                                </div>
                                <div class="setting-control">
                                    <input type="number" value="30" min="5" max="120" class="setting-input small" />
                                    <span class="setting-unit">seconds</span>
                                </div>
                            </div>
                            <div class="setting-row">
                                <div class="setting-info">
                                    <span class="setting-label">Retry attempts</span>
                                    <span class="setting-description">Number of retry attempts on failure</span>
                                </div>
                                <input type="number" value="5" min="0" max="20" class="setting-input small" />
                            </div>
                        </div>
                    </div>
                </div>

            {:else}
                <!-- Other Views Placeholder -->
                <div class="empty-state">
                    <div class="empty-icon">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1">
                            <rect x="3" y="3" width="18" height="18" rx="2"/>
                            <path d="M3 9h18M9 21V9"/>
                        </svg>
                    </div>
                    <h3>{activeNav.charAt(0).toUpperCase() + activeNav.slice(1)}</h3>
                    <p>This section is under development</p>
                </div>
            {/if}
        </div>
    </main>
</div>

<!-- Add Download Modal -->
{#if showAddModal}
    <Modal title="Add Download" onclose={closeAddModal}>
        <form class="modal-form" onsubmit={(e) => { e.preventDefault(); void handleAddDownload(); }}>
            <Input
                type="url"
                label="URL"
                bind:value={downloadUrl}
                placeholder="Paste a URL, magnet link, or torrent"
                autofocus
            />

            <div class="form-row">
                <div class="form-group flex-1">
                    <label class="form-label">Save to</label>
                    <div class="input-with-button">
                        <input
                            type="text"
                            bind:value={downloadDestination}
                            placeholder="~/Downloads"
                            class="form-input"
                        />
                        <Button variant="secondary">Browse</Button>
                    </div>
                </div>
            </div>

            <Input
                type="text"
                label="File name"
                optional
                bind:value={downloadFileName}
                placeholder="Auto-detect from URL"
            />

            <details class="advanced-options">
                <summary>Advanced Options</summary>
                <div class="advanced-content">
                    <div class="form-row">
                        <div class="form-group">
                            <label class="form-label">Connections</label>
                            <input
                                type="number"
                                bind:value={downloadConnections}
                                min="1"
                                max="32"
                                class="form-input small"
                            />
                        </div>
                        <div class="form-group">
                            <label class="form-label">Priority</label>
                            <select class="form-input">
                                <option>Normal</option>
                                <option>High</option>
                                <option>Low</option>
                            </select>
                        </div>
                    </div>
                    <div class="form-checkbox">
                        <label>
                            <input type="checkbox" bind:checked={autoStart} />
                            <span>Start automatically</span>
                        </label>
                    </div>
                </div>
            </details>

            {#if addError}
                <div class="form-error">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <circle cx="12" cy="12" r="10"/>
                        <path d="M12 8v4M12 16h.01"/>
                    </svg>
                    {addError}
                </div>
            {/if}
        </form>

        {#snippet footer()}
            <Button variant="secondary" onclick={closeAddModal}>Cancel</Button>
            <Button variant="primary" loading={isAdding} onclick={handleAddDownload}>
                {isAdding ? "Adding..." : "Add Download"}
            </Button>
        {/snippet}
    </Modal>
{/if}

<!-- Search Modal -->
{#if showSearchModal}
    <div class="modal-overlay" onclick={() => showSearchModal = false}>
        <div class="search-modal" onclick={(e) => e.stopPropagation()}>
            <div class="search-input-wrapper">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                    <circle cx="11" cy="11" r="8"/>
                    <path d="M21 21l-4.35-4.35"/>
                </svg>
                <input
                    type="text"
                    bind:value={searchQuery}
                    placeholder="Search downloads..."
                    class="search-input"
                    autofocus
                />
                <kbd>ESC</kbd>
            </div>
            {#if searchQuery}
                <div class="search-results">
                    {#each downloads.filter(d => d.file_name.toLowerCase().includes(searchQuery.toLowerCase())) as download}
                        <button class="search-result" onclick={() => { showSearchModal = false; activeNav = "downloads"; }}>
                            <span class="result-name">{download.file_name}</span>
                            <span class="result-status {download.status.toLowerCase()}">{download.status}</span>
                        </button>
                    {:else}
                        <div class="no-results">No downloads found</div>
                    {/each}
                </div>
            {/if}
        </div>
    </div>
{/if}

<style>
    /* App Container */
    .app-container {
        display: flex;
        height: 100vh;
        overflow: hidden;
    }

    /* Sidebar */
    .sidebar {
        width: 220px;
        flex-shrink: 0;
        background: var(--color-glass-2);
        backdrop-filter: blur(40px) saturate(180%);
        -webkit-backdrop-filter: blur(40px) saturate(180%);
        border-right: 1px solid var(--color-glass-border);
        display: flex;
        flex-direction: column;
    }

    .sidebar-content {
        display: flex;
        flex-direction: column;
        height: 100%;
        padding: 16px 12px;
    }

    .sidebar-logo {
        display: flex;
        align-items: center;
        gap: 10px;
        padding: 8px 12px;
        margin-bottom: 24px;
    }

    .logo-icon {
        width: 32px;
        height: 32px;
        background: linear-gradient(135deg, var(--color-accent) 0%, #5856D6 100%);
        border-radius: 8px;
        display: flex;
        align-items: center;
        justify-content: center;
        color: white;
    }

    .logo-icon svg {
        width: 18px;
        height: 18px;
    }

    .logo-text {
        font-size: 16px;
        font-weight: 600;
        color: var(--color-text-primary);
        letter-spacing: -0.3px;
    }

    .sidebar-nav {
        display: flex;
        flex-direction: column;
        gap: 2px;
    }

    .sidebar-nav.secondary {
        margin-top: auto;
    }

    .sidebar-separator {
        height: 1px;
        background: var(--color-glass-border);
        margin: 16px 12px;
    }

    .sidebar-speed {
        padding: 12px;
        margin-top: 16px;
    }

    .speed-indicator {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 10px 12px;
        background: var(--color-accent-dim);
        border-radius: 10px;
        color: var(--color-accent);
        font-size: 12px;
        font-weight: 600;
    }

    .speed-indicator svg {
        width: 14px;
        height: 14px;
    }

    /* Main Content */
    .main-content {
        flex: 1;
        display: flex;
        flex-direction: column;
        overflow: hidden;
        background: var(--color-glass-1);
    }

    .content-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 16px 24px;
        border-bottom: 1px solid var(--color-glass-border);
        background: var(--color-glass-2);
        backdrop-filter: blur(20px);
        -webkit-backdrop-filter: blur(20px);
    }

    .header-title h1 {
        font-size: 18px;
        font-weight: 600;
        color: var(--color-text-primary);
        margin: 0;
        letter-spacing: -0.3px;
    }

    .header-actions {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .header-btn {
        display: flex;
        align-items: center;
        justify-content: center;
        gap: 6px;
        padding: 8px 12px;
        background: var(--color-glass-4);
        border: 1px solid var(--color-glass-border);
        border-radius: 8px;
        color: var(--color-text-secondary);
        font-size: 13px;
        font-weight: 500;
        cursor: pointer;
        transition: all 0.15s ease;
    }

    .header-btn svg {
        width: 16px;
        height: 16px;
    }

    .header-btn:hover {
        background: var(--color-glass-5);
        color: var(--color-text-primary);
        border-color: var(--color-glass-border-light);
    }

    .content-body {
        flex: 1;
        overflow-y: auto;
        padding: 24px;
    }

    /* Dashboard */
    .dashboard {
        max-width: 900px;
    }

    .stats-grid {
        display: grid;
        grid-template-columns: repeat(4, 1fr);
        gap: 16px;
        margin-bottom: 32px;
    }

    .dashboard-section {
        margin-bottom: 32px;
    }

    .section-title {
        font-size: 13px;
        font-weight: 600;
        color: var(--color-text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
        margin: 0 0 16px 0;
    }

    .downloads-list {
        display: flex;
        flex-direction: column;
        gap: 12px;
    }

    /* Completed List */
    .completed-list {
        display: flex;
        flex-direction: column;
        gap: 2px;
    }

    .completed-item {
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 12px 16px;
        background: var(--color-glass-3);
        border-radius: 10px;
        transition: all 0.15s ease;
    }

    .completed-item:hover {
        background: var(--color-glass-hover);
    }

    .completed-icon {
        width: 28px;
        height: 28px;
        background: var(--color-success-dim);
        border-radius: 7px;
        display: flex;
        align-items: center;
        justify-content: center;
        color: var(--color-success);
    }

    .completed-icon svg {
        width: 14px;
        height: 14px;
    }

    .completed-info {
        flex: 1;
        display: flex;
        align-items: center;
        gap: 12px;
        min-width: 0;
    }

    .completed-name {
        font-size: 13px;
        color: var(--color-text-primary);
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .completed-size {
        font-size: 12px;
        color: var(--color-text-tertiary);
        flex-shrink: 0;
    }

    .action-btn-small {
        width: 28px;
        height: 28px;
        background: transparent;
        border: none;
        border-radius: 6px;
        color: var(--color-text-tertiary);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s ease;
        opacity: 0;
    }

    .completed-item:hover .action-btn-small {
        opacity: 1;
    }

    .action-btn-small:hover {
        background: var(--color-glass-4);
        color: var(--color-text-primary);
    }

    .action-btn-small svg {
        width: 14px;
        height: 14px;
    }

    /* Empty State */
    .empty-state {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        padding: 80px 40px;
        text-align: center;
    }

    .empty-icon {
        width: 80px;
        height: 80px;
        background: var(--color-glass-3);
        border-radius: 20px;
        display: flex;
        align-items: center;
        justify-content: center;
        color: var(--color-text-tertiary);
        margin-bottom: 24px;
    }

    .empty-icon svg {
        width: 40px;
        height: 40px;
    }

    .empty-state h3 {
        font-size: 17px;
        font-weight: 600;
        color: var(--color-text-primary);
        margin: 0 0 8px 0;
    }

    .empty-state p {
        font-size: 14px;
        color: var(--color-text-tertiary);
        margin: 0 0 24px 0;
    }

    /* Settings */
    .settings-view {
        max-width: 700px;
    }

    .settings-section {
        margin-bottom: 32px;
    }

    .settings-section-title {
        font-size: 13px;
        font-weight: 600;
        color: var(--color-text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
        margin: 0 0 16px 0;
    }

    .settings-group {
        background: var(--color-glass-3);
        border: 1px solid var(--color-glass-border);
        border-radius: 14px;
        overflow: hidden;
    }

    .setting-row {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 20px;
        padding: 16px 20px;
        border-bottom: 1px solid var(--color-glass-border);
    }

    .setting-row:last-child {
        border-bottom: none;
    }

    .setting-info {
        flex: 1;
    }

    .setting-label {
        display: block;
        font-size: 13px;
        font-weight: 500;
        color: var(--color-text-primary);
        margin-bottom: 2px;
    }

    .setting-description {
        display: block;
        font-size: 12px;
        color: var(--color-text-tertiary);
    }

    .setting-control {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .setting-input {
        width: 200px;
    }

    .setting-input.small {
        width: 80px;
        text-align: center;
    }

    .setting-unit {
        font-size: 12px;
        color: var(--color-text-tertiary);
    }

    .theme-selector {
        display: flex;
        gap: 8px;
    }

    .theme-option {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 10px 16px;
        background: var(--color-glass-4);
        border: 2px solid transparent;
        border-radius: 10px;
        color: var(--color-text-secondary);
        font-size: 13px;
        font-weight: 500;
        cursor: pointer;
        transition: all 0.15s ease;
    }

    .theme-option svg {
        width: 18px;
        height: 18px;
    }

    .theme-option:hover {
        background: var(--color-glass-5);
        color: var(--color-text-primary);
    }

    .theme-option.active {
        background: var(--color-accent-dim);
        border-color: var(--color-accent);
        color: var(--color-accent);
    }

    /* Modal Form */
    .modal-form {
        display: flex;
        flex-direction: column;
        gap: 20px;
    }

    .form-group {
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .form-group.flex-1 {
        flex: 1;
    }

    .form-label {
        font-size: 12px;
        font-weight: 500;
        color: var(--color-text-secondary);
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

    .form-input.small {
        width: auto;
        min-width: 100px;
    }

    .form-row {
        display: flex;
        gap: 16px;
    }

    .input-with-button {
        display: flex;
        gap: 8px;
    }

    .input-with-button .form-input {
        flex: 1;
    }

    .advanced-options {
        padding: 16px;
        background: var(--color-glass-4);
        border-radius: 12px;
    }

    .advanced-options summary {
        font-size: 13px;
        font-weight: 500;
        color: var(--color-text-secondary);
        cursor: pointer;
        user-select: none;
    }

    .advanced-options summary:hover {
        color: var(--color-text-primary);
    }

    .advanced-content {
        margin-top: 16px;
        display: flex;
        flex-direction: column;
        gap: 12px;
    }

    .form-checkbox {
        display: flex;
        align-items: center;
    }

    .form-checkbox label {
        display: flex;
        align-items: center;
        gap: 10px;
        font-size: 13px;
        color: var(--color-text-secondary);
        cursor: pointer;
    }

    .form-checkbox input[type="checkbox"] {
        width: 18px;
        height: 18px;
        accent-color: var(--color-accent);
    }

    .form-error {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 12px 14px;
        background: var(--color-error-dim);
        border: 1px solid rgba(255, 69, 58, 0.3);
        border-radius: 10px;
        font-size: 13px;
        color: var(--color-error);
    }

    .form-error svg {
        width: 16px;
        height: 16px;
        flex-shrink: 0;
    }

    /* Search Modal */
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

    .search-modal {
        width: 560px;
        max-width: 90vw;
        background: var(--color-modal-bg);
        backdrop-filter: blur(64px) saturate(200%);
        -webkit-backdrop-filter: blur(64px) saturate(200%);
        border: 1px solid var(--color-glass-border-light);
        border-radius: 16px;
        box-shadow: var(--shadow-elevated);
        overflow: hidden;
        animation: slideUp 0.2s ease;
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

    .search-input-wrapper {
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 16px 20px;
        border-bottom: 1px solid var(--color-glass-border);
    }

    .search-input-wrapper svg {
        width: 20px;
        height: 20px;
        color: var(--color-text-tertiary);
        flex-shrink: 0;
    }

    .search-input {
        flex: 1;
        background: transparent;
        border: none;
        font-size: 16px;
        color: var(--color-text-primary);
        outline: none;
    }

    .search-input::placeholder {
        color: var(--color-text-tertiary);
    }

    .search-input-wrapper kbd {
        padding: 4px 8px;
        background: var(--color-glass-4);
        border-radius: 5px;
        font-size: 11px;
        font-family: inherit;
        color: var(--color-text-tertiary);
    }

    .search-results {
        max-height: 320px;
        overflow-y: auto;
    }

    .search-result {
        display: flex;
        align-items: center;
        justify-content: space-between;
        width: 100%;
        padding: 12px 20px;
        background: transparent;
        border: none;
        text-align: left;
        cursor: pointer;
        transition: background 0.1s ease;
    }

    .search-result:hover {
        background: var(--color-glass-hover);
    }

    .result-name {
        font-size: 14px;
        color: var(--color-text-primary);
    }

    .result-status {
        font-size: 11px;
        padding: 3px 8px;
        border-radius: 6px;
        font-weight: 500;
    }

    .result-status.downloading {
        background: var(--color-accent-dim);
        color: var(--color-accent);
    }

    .result-status.completed {
        background: var(--color-success-dim);
        color: var(--color-success);
    }

    .result-status.paused {
        background: var(--color-warning-dim);
        color: var(--color-warning);
    }

    .result-status.queued {
        background: var(--color-glass-4);
        color: var(--color-text-secondary);
    }

    .no-results {
        padding: 40px 20px;
        text-align: center;
        color: var(--color-text-tertiary);
        font-size: 14px;
    }

    /* Responsive */
    @media (max-width: 900px) {
        .stats-grid {
            grid-template-columns: repeat(2, 1fr);
        }
    }

    @media (max-width: 600px) {
        .sidebar {
            width: 60px;
        }

        .sidebar-logo .logo-text,
        .sidebar-nav :global(.nav-text),
        .sidebar-nav :global(.nav-badge) {
            display: none;
        }

        .stats-grid {
            grid-template-columns: 1fr;
        }
    }
</style>
