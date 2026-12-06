import { enqueueCommand, type Callback } from "./commands";
import { nativeOps } from "./native";

export class Discord {
    update_activity(activity: string, done?: Callback<void>): void {
        enqueueCommand<void>(requestId => {
            nativeOps.op_discord_update_activity(requestId, activity);
        }, done);
    }
}