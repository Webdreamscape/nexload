export type DownloadStatus =
    | "Queued"
    | "Downloading"
    | "Paused"
    | "Completed"
    | "Failed"
    | "Cancelled"

export type DownloadType =
    | "Http"
    | "Https"
    | "Torrent"
    | "Magnet"

export interface Download {
    id: string;
    url: string;
    file_name: string;
    destination: string;
    total_size: number;
    downloaded_size: number;
    status: DownloadStatus;
    download_type: DownloadType
    speed: number;
}

export interface DownloadProgressEvent {
    id: string;
    downloaded_size: number;
    total_size: number;
    speed: number;
    status: DownloadStatus;
}