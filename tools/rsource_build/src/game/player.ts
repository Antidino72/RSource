import { enqueueCommand, type Callback } from "./commands";
import { nativeOps } from "./native";

export class Player {
    setSpeed(speed: number, done?: Callback<void>): void {
        this.setWalkSpeed(speed, done);
    }

    setWalkSpeed(speed: number, done?: Callback<void>): void {
        validateSpeed(speed, "walk speed");
        enqueueCommand<void>(requestId => {
            nativeOps.op_player_set_walk_speed(requestId, speed);
        }, done);
    }

    setRunSpeed(speed: number, done?: Callback<void>): void {
        validateSpeed(speed, "run speed");
        enqueueCommand<void>(requestId => {
            nativeOps.op_player_set_run_speed(requestId, speed);
        }, done);
    }
}

function validateSpeed(speed: number, name: string): void {
    if (!Number.isFinite(speed) || speed <= 0) {
        throw new RangeError(`Player ${name} must be a finite number greater than zero`);
    }
}