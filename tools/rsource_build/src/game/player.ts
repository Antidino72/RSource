import { enqueueCommand } from "./commands";
import { nativeOps } from "./native";

export class Player {
    setSpeed(speed: number): Promise<void> {
        return this.setWalkSpeed(speed);
    }

    setWalkSpeed(speed: number): Promise<void> {
        validateSpeed(speed, "walk speed");
        return enqueueCommand<void>(requestId => {
            nativeOps.op_player_set_walk_speed(requestId, speed);
        });
    }

    setRunSpeed(speed: number): Promise<void> {
        validateSpeed(speed, "run speed");
        return enqueueCommand<void>(requestId => {
            nativeOps.op_player_set_run_speed(requestId, speed);
        });
    }
}

function validateSpeed(speed: number, name: string): void {
    if (!Number.isFinite(speed) || speed <= 0) {
        throw new RangeError(`Player ${name} must be a finite number greater than zero`);
    }
}
