import { enqueueCommand, parseThen, type Callback } from "./commands";
import { nativeOps } from "./native";

export type HudValue = string | number | boolean | null | HudValue[] | { [key: string]: HudValue };

export class Ui {
    loadHud(id: string, done?: Callback<HudHandle>): void {
        enqueueCommand<unknown>(requestId => {
            nativeOps.op_ui_load(requestId, id);
        }, parseThen(value => {
            if (typeof value !== "number"
                || !Number.isInteger(value)
                || value <= 0
                || value > 0xffffffff) {
                throw new Error("HUD load returned an invalid instance handle");
            }
            return new HudHandle(id, value);
        }, done));
    }
}

export class HudHandle {
    constructor(
        readonly id: string,
        private readonly instanceId: number,
    ) {}

    update(values: Record<string, HudValue>, done?: Callback<void>): void {
        enqueueCommand<void>(requestId => {
            nativeOps.op_ui_update(
                requestId,
                this.instanceId,
                JSON.stringify(values),
            );
        }, done);
    }

    set(values: Record<string, HudValue>, done?: Callback<void>): void {
        this.update(values, done);
    }

    setVisible(visible: boolean, done?: Callback<void>): void {
        enqueueCommand<void>(requestId => {
            nativeOps.op_ui_visibility(requestId, this.instanceId, visible);
        }, done);
    }

    show(done?: Callback<void>): void {
        this.setVisible(true, done);
    }

    hide(done?: Callback<void>): void {
        this.setVisible(false, done);
    }

    unload(done?: Callback<void>): void {
        enqueueCommand<void>(requestId => {
            nativeOps.op_ui_unload(requestId, this.instanceId);
        }, done);
    }
}