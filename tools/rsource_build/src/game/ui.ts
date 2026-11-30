import { enqueueCommand } from "./commands";
import { nativeOps } from "./native";

export type HudValue = string | number | boolean | null | HudValue[] | { [key: string]: HudValue };

export class Ui {
    loadHud(id: string): Promise<HudHandle> {
        return enqueueCommand<number>(requestId => {
            nativeOps.op_ui_load(requestId, id);
        }).then(instanceId => {
            if (typeof instanceId !== "number") {
                throw new Error("HUD load returned an invalid instance handle");
            }
            return new HudHandle(id, instanceId);
        });
    }
}

export class HudHandle {
    constructor(
        readonly id: string,
        private readonly instanceId: number,
    ) {}

    update(values: Record<string, HudValue>): Promise<void> {
        return enqueueCommand<void>(requestId => {
            nativeOps.op_ui_update(
                requestId,
                this.instanceId,
                JSON.stringify(values),
            );
        });
    }

    set(values: Record<string, HudValue>): Promise<void> {
        return this.update(values);
    }

    setVisible(visible: boolean): Promise<void> {
        return enqueueCommand<void>(requestId => {
            nativeOps.op_ui_visibility(requestId, this.instanceId, visible);
        });
    }

    show(): Promise<void> {
        return this.setVisible(true);
    }

    hide(): Promise<void> {
        return this.setVisible(false);
    }

    unload(): Promise<void> {
        return enqueueCommand<void>(requestId => {
            nativeOps.op_ui_unload(requestId, this.instanceId);
        });
    }
}