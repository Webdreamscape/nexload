import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Download, DownloadProgressEvent } from "../types/download";

export interface CreateDownloadRequest {
    url: string;
    fileName: string;
    destination: string;
}

export async function createDownload(request: CreateDownloadRequest): Promise<Download> {
    return invoke<Download>("create_download", {
        url: request.url,
        fileName: request.fileName,
        destination: request.destination
    });
}

export async function getDownloads(): Promise<Download[]> {
    return invoke<Download[]>("get_downloads");
}

export async function getDownload(id: string): Promise<Download> {
    return invoke<Download>("get_download", { id });
}

export async function pauseDownload(id: string): Promise<Download> {
    return invoke<Download>("pause_download", { id });
}

export async function resumeDownload(id: string): Promise<Download> {
    return invoke<Download>("resume_download", { id });
}

export async function cancelDownload(id: string): Promise<Download> {
    return invoke<Download>("cancel_download", { id });
}

export async function greet(name: string): Promise<string> {
    return invoke<string>("greet", { name });
}

export function onDownloadProgress(
    callback: (event: DownloadProgressEvent) => void
): Promise<UnlistenFn> {
    return listen<DownloadProgressEvent>("download-progress", (event) => {
        callback(event.payload);
    });
}