import {invoke} from "@tauri-apps/api/core";
import type {Download} from "../types/download";

export interface CreateDownloadRequest {
    url: string;
    fileName: string;
    destination: string;
}

export async function createDownload(request: CreateDownloadRequest) : Promise<Download> {
    return invoke<Download>("create_download",{
        url: request.url,
        fileName: request.fileName,
        destination: request.destination
    });
}