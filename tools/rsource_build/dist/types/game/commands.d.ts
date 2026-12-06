export type Callback<T> = (error: Error | null, value?: T) => void;
export declare function toError(error: unknown): Error;
/** Transmet le résultat au callback ; sans callback, l'erreur est journalisée. */
export declare function deliver<T>(done: Callback<T> | undefined, error: Error | null, value?: T): void;
export declare function enqueueCommand<T>(send: (requestId: number) => void, done?: Callback<T>): void;
export declare function pollCommandResults(): void;
/** Enchaîne un parseur sur la valeur reçue du moteur, avant de la transmettre au callback. */
export declare function parseThen<T>(parse: (value: unknown) => T, done?: Callback<T>): Callback<unknown>;
