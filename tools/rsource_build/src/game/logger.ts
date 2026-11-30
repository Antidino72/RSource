
import { nativeOps } from "./native";

export class Logger {
    info(message: string): void {
        nativeOps.op_log(`[INFO] ${message}`);
    }

    warn(message: string): void {
        nativeOps.op_log(`[WARN] ${message}`);
    }

    error(message: string): void {
        nativeOps.op_log(`[ERROR] ${message}`);
    }

    debug(message: string): void {
        nativeOps.op_log(`[DEBUG] ${message}`);
    }
}
