import { enqueueCommand, parseThen, type Callback } from "./commands";
import { nativeOps } from "./native";

export interface MapInfo {
    name: string;
    version: string;
    author: string | null;
    description: string | null;
}

export class MapApi {
    load(path: string, done?: Callback<MapInfo>): void {
        validateMapPath(path);
        enqueueCommand<unknown>(requestId => {
            nativeOps.op_map_load(requestId, path);
        }, parseThen(value => parseMapInfo(value, false), done));
    }

    unload(done?: Callback<void>): void {
        enqueueCommand<void>(requestId => {
            nativeOps.op_map_unload(requestId);
        }, done);
    }

    current(done?: Callback<MapInfo | null>): void {
        enqueueCommand<unknown>(requestId => {
            nativeOps.op_map_current(requestId);
        }, parseThen(value => parseMapInfo(value, true), done));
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
    // ?? convertit undefined (champ absent du JSON) en null
    const author = info.author ?? null;
    const description = info.description ?? null;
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