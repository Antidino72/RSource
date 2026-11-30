
export class Logger {
   log(message: string): void {
       Deno.core.ops.op_log("[Log]"+message)
   }
   warn(message: string): void {
       Deno.core.ops.op_log("[Warn]"+message)
   }
   error(message: string): void {
       Deno.core.ops.op_log("[Error]"+message)
   }
}
