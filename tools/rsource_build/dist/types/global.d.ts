import type { RSource } from "../game/game";

declare global {
    var RSource: RSource;
    var onStart: (() => void) | undefined;
    var onUpdate: ((deltaSeconds: number) => void) | undefined;
}

export {};