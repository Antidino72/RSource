const { op_log, op_speed, op_greet } = Deno.core.ops;

let health = 10;


op_log("script started");
op_log(op_greet("Rust"));
op_speed(10000)

globalThis.onStart = () => {
    op_log("game started");
};

globalThis.onUpdate = (dt) => {

};