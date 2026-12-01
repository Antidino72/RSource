export declare function enqueueCommand<T>(send: (requestId: number) => void): Promise<T>;
export declare function pollCommandResults(): void;
