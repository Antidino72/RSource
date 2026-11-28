const { op_log, op_add,op_speed, op_greet, op_report } = Deno.core.ops;

let health = 10;


op_log("script started");
op_log(op_greet("Rust"));
op_speed(10000)


/*
globalThis.onUpdate = (dt) => {
    health -= dt;
    op_log(`health = ${health.toFixed(2)}`);
    return health;
};

// Rust calls this each frame; the result goes back through an op
globalThis.tick = (dt) => {
    op_report(onUpdate(dt));
    op_log("Hi")
};

*/