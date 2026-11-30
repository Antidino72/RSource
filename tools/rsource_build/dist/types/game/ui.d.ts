export type HudValue = string | number | boolean | null | HudValue[] | {
    [key: string]: HudValue;
};
export declare class Ui {
    loadHud(id: string): Promise<HudHandle>;
}
export declare class HudHandle {
    readonly id: string;
    private readonly instanceId;
    constructor(id: string, instanceId: number);
    update(values: Record<string, HudValue>): Promise<void>;
    set(values: Record<string, HudValue>): Promise<void>;
    setVisible(visible: boolean): Promise<void>;
    show(): Promise<void>;
    hide(): Promise<void>;
    unload(): Promise<void>;
}
