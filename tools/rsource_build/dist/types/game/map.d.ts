import { type Callback } from "./commands";
export interface MapInfo {
    name: string;
    version: string;
    author: string | null;
    description: string | null;
}
export declare class MapApi {
    load(path: string, done?: Callback<MapInfo>): void;
    unload(done?: Callback<void>): void;
    current(done?: Callback<MapInfo | null>): void;
}
