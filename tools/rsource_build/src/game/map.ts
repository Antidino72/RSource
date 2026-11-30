import { enqueueCommand } from "./commands";
import { nativeOps } from "./native";

export interface MapInfo {
    name: string;
    version: string;
    author: string | null;
    description: string | null;
}

export class MapApi {
    load(path: string): Promise<MapInfo> {
        validateMapPath(path);
        return enqueueCommand<unknown>(requestId => {
            nativeOps.op_map_load(requestId, path);
        }).then(value => parseMapInfo(value, false));
    }

    unload(): Promise<void> {
        return enqueueCommand<void>(requestId => {
            nativeOps.op_map_unload(requestId);
        });
    }

    current(): Promise<MapInfo | null> {
        return enqueueCommand<unknown>(requestId => {
            nativeOps.op_map_current(requestId);
        }).then(value => parseMapInfo(value, true));
    }
}

function validateMapPath(path: string): void {
    if (typeof path !== "string") {
        throw new TypeError("Map path must be a string");
    }
    if (path.trim().length === 0) {
        throw new TypeError("Map path must not be empty");
    }
}

function parseMapInfo(value: unknown, nullable: true): MapInfo | null;
function parseMapInfo(value: unknown, nullable: false): MapInfo;
function parseMapInfo(value: unknown, nullable: boolean): MapInfo | null {
    if (value === null && nullable) return null;
    if (typeof value !== "object" || value === null) {
        throw new Error("Engine returned invalid map metadata");
    }

    const info = value as Record<string, unknown>;
    const author = info.author;
    const description = info.description;
    if (typeof info.name !== "string"
        || typeof info.version !== "string"
        || (author !== null && typeof author !== "string")
        || (description !== null && typeof description !== "string")) {
        throw new Error("Engine returned invalid map metadata");
    }

    return {
        name: info.name,
        version: info.version,
        author,
        description,
    };
}
