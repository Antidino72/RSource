export interface MapInfo {
    name: string;
    version: string;
    author: string | null;
    description: string | null;
}
export declare class MapApi {
    load(path: string): Promise<MapInfo>;
    unload(): Promise<void>;
    current(): Promise<MapInfo | null>;
}
