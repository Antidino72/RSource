import { type Callback } from "./commands";
export type HudValue = string | number | boolean | null | HudValue[] | {
    [key: string]: HudValue;
};
export declare class Ui {
    loadHud(id: string, done?: Callback<HudHandle>): void;
}
export declare class HudHandle {
    readonly id: string;
    private readonly instanceId;
    constructor(id: string, instanceId: number);
    update(values: Record<string, HudValue>, done?: Callback<void>): void;
    set(values: Record<string, HudValue>, done?: Callback<void>): void;
    setVisible(visible: boolean, done?: Callback<void>): void;
    show(done?: Callback<void>): void;
    hide(done?: Callback<void>): void;
    unload(done?: Callback<void>): void;
}
