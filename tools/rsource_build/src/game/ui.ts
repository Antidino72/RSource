export type HudValue = string | number | boolean | null | HudValue[] | { [key: string]: HudValue };

export interface HudCommandResult {
    request_id: number;
    ok: boolean;
    value?: unknown;
    error?: string;
}

interface UiNativeOps {
    op_ui_load(requestId: number, hudId: string): void;
    op_ui_update(requestId: number, instanceId: number, values: string): void;
    op_ui_visibility(requestId: number, instanceId: number, visible: boolean): void;
    op_ui_unload(requestId: number, instanceId: number): void;
    op_ui_poll(): string;
}

const nativeUiOps = Deno.core.ops as unknown as UiNativeOps;

type PendingRequest = {
    resolve: (value: unknown) => void;
    reject: (error: Error) => void;
};

let nextRequestId = 1;
const pendingRequests = new Map<number, PendingRequest>();

function enqueue<T>(send: (requestId: number) => void): Promise<T> {
    const requestId = nextRequestId++;
    return new Promise<T>((resolve, reject) => {
        pendingRequests.set(requestId, {
            resolve: value => resolve(value as T),
            reject,
        });
        try {
            send(requestId);
        } catch (error) {
            pendingRequests.delete(requestId);
            reject(error instanceof Error ? error : new Error(String(error)));
        }
    });
}

export function pollUiCommands(): void {
    const results = JSON.parse(nativeUiOps.op_ui_poll()) as HudCommandResult[];
    for (const result of results) {
        const pending = pendingRequests.get(result.request_id);
        if (!pending) continue;
        pendingRequests.delete(result.request_id);
        if (result.ok) pending.resolve(result.value);
        else pending.reject(new Error(result.error ?? "HUD command failed"));
    }
}

export class Ui {
    loadHud(id: string): Promise<HudHandle> {
        return enqueue<number>(requestId => {
            nativeUiOps.op_ui_load(requestId, id);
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
        return enqueue<void>(requestId => {
            nativeUiOps.op_ui_update(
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
        return enqueue<void>(requestId => {
            nativeUiOps.op_ui_visibility(requestId, this.instanceId, visible);
        });
    }

    show(): Promise<void> {
        return this.setVisible(true);
    }

    hide(): Promise<void> {
        return this.setVisible(false);
    }

    unload(): Promise<void> {
        return enqueue<void>(requestId => {
            nativeUiOps.op_ui_unload(requestId, this.instanceId);
        });
    }
}