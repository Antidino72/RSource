declare namespace Deno {
    namespace core {
        const ops: {
            op_speed(speed: number): void;
            op_log(message: string): void;
        };
    }
}
