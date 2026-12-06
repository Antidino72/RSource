import { nativeOps } from "./native";

export type Callback<T> = (error: Error | null, value?: T) => void;

interface CommandResult {
    request_id: number;
    ok: boolean;
    value?: unknown;
    error?: string;
}

const pendingCommands = new Map<number, (error: Error | null, value?: unknown) => void>();
let nextRequestId = 1;

function nextId(): number {
    for (let attempt = 0; attempt < 0xffffffff; attempt += 1) {
        const requestId = nextRequestId;
        nextRequestId = nextRequestId === 0xffffffff ? 1 : nextRequestId + 1;
        if (!pendingCommands.has(requestId)) return requestId;
    }
    throw new Error("Too many RSource commands are waiting for responses");
}

export function toError(error: unknown): Error {
    return error instanceof Error ? error : new Error(String(error));
}

/** Transmet le résultat au callback ; sans callback, l'erreur est journalisée. */
export function deliver<T>(done: Callback<T> | undefined, error: Error | null, value?: T): void {
    if (done) {
        done(error, value);
    } else if (error) {
        nativeOps.op_log(`[ERROR] ${error.message}`);
    }
}

export function enqueueCommand<T>(send: (requestId: number) => void, done?: Callback<T>): void {
    const requestId = nextId();
    pendingCommands.set(requestId, (error, value) => deliver(done, error, value as T | undefined));
    try {
        send(requestId);
    } catch (error) {
        pendingCommands.delete(requestId);
        deliver(done, toError(error));
    }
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
            `Unable to read engine command responses: ${toError(error).message}`,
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
        const done = pendingCommands.get(result.request_id);
        if (!done) continue;
        pendingCommands.delete(result.request_id);
        if (result.ok) done(null, result.value);
        else done(new Error(result.error ?? "Engine command failed without an error message"));
    }
}

function rejectPending(error: Error): void {
    const callbacks = [...pendingCommands.values()];
    pendingCommands.clear();
    for (const done of callbacks) done(error);
}

/** Enchaîne un parseur sur la valeur reçue du moteur, avant de la transmettre au callback. */
export function parseThen<T>(
    parse: (value: unknown) => T,
    done?: Callback<T>,
): Callback<unknown> {
    return (error, value) => {
        if (error) return deliver(done, error);
        let parsed: T;
        try {
            parsed = parse(value);
        } catch (parseError) {
            return deliver(done, toError(parseError));
        }
        deliver(done, null, parsed);
    };
}