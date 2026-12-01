import { nativeOps } from "./native";

interface CommandResult {
    request_id: number;
    ok: boolean;
    value?: unknown;
    error?: string;
}

interface PendingCommand {
    resolve: (value: unknown) => void;
    reject: (error: Error) => void;
}

const pendingCommands = new Map<number, PendingCommand>();
let nextRequestId = 1;

function nextId(): number {
    for (let attempt = 0; attempt < 0xffffffff; attempt += 1) {
        const requestId = nextRequestId;
        nextRequestId = nextRequestId === 0xffffffff ? 1 : nextRequestId + 1;
        if (!pendingCommands.has(requestId)) return requestId;
    }
    throw new Error("Too many RSource commands are waiting for responses");
}

export function enqueueCommand<T>(send: (requestId: number) => void): Promise<T> {
    const requestId = nextId();
    return new Promise<T>((resolve, reject) => {
        pendingCommands.set(requestId, {
            resolve: value => resolve(value as T),
            reject,
        });
        try {
            send(requestId);
        } catch (error) {
            pendingCommands.delete(requestId);
            reject(error instanceof Error ? error : new Error(String(error)));
        }
    });
}

function isCommandResult(value: unknown): value is CommandResult {
    if (typeof value !== "object" || value === null) return false;
    const result = value as Record<string, unknown>;
    return typeof result.request_id === "number"
        && Number.isInteger(result.request_id)
        && result.request_id > 0
        && result.request_id <= 0xffffffff
        && typeof result.ok === "boolean"
        && (result.error === undefined || typeof result.error === "string");
}

export function pollCommandResults(): void {
    let results: unknown;
    try {
        results = JSON.parse(nativeOps.op_command_poll());
    } catch (error) {
        const failure = new Error(
            `Unable to read engine command responses: ${error instanceof Error ? error.message : String(error)}`,
        );
        rejectPending(failure);
        throw failure;
    }

    if (!Array.isArray(results) || !results.every(isCommandResult)) {
        const failure = new Error("Engine returned malformed command responses");
        rejectPending(failure);
        throw failure;
    }

    for (const result of results) {
        const pending = pendingCommands.get(result.request_id);
        if (!pending) continue;
        pendingCommands.delete(result.request_id);
        if (result.ok) pending.resolve(result.value);
        else pending.reject(new Error(result.error ?? "Engine command failed without an error message"));
    }
}

function rejectPending(error: Error): void {
    for (const pending of pendingCommands.values()) pending.reject(error);
    pendingCommands.clear();
}
