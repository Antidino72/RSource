import { type Callback } from "./commands";
export declare class Player {
    setSpeed(speed: number, done?: Callback<void>): void;
    setWalkSpeed(speed: number, done?: Callback<void>): void;
    setRunSpeed(speed: number, done?: Callback<void>): void;
}
