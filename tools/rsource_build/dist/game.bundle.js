"use strict";
(() => {
  // src/game/native.ts
  var nativeOps = Deno.core.ops;

  // src/game/commands.ts
  var pendingCommands = /* @__PURE__ */ new Map();
  var nextRequestId = 1;
  function nextId() {
    for (let attempt = 0; attempt < 4294967295; attempt += 1) {
      const requestId = nextRequestId;
      nextRequestId = nextRequestId === 4294967295 ? 1 : nextRequestId + 1;
      if (!pendingCommands.has(requestId)) return requestId;
    }
    throw new Error("Too many RSource commands are waiting for responses");
  }
  function toError(error) {
    return error instanceof Error ? error : new Error(String(error));
  }
  function deliver(done, error, value) {
    if (done) {
      done(error, value);
    } else if (error) {
      nativeOps.op_log(`[ERROR] ${error.message}`);
    }
  }
  function enqueueCommand(send, done) {
    const requestId = nextId();
    pendingCommands.set(requestId, (error, value) => deliver(done, error, value));
    try {
      send(requestId);
    } catch (error) {
      pendingCommands.delete(requestId);
      deliver(done, toError(error));
    }
  }
  function isCommandResult(value) {
    if (typeof value !== "object" || value === null) return false;
    const result = value;
    return typeof result.request_id === "number" && Number.isInteger(result.request_id) && result.request_id > 0 && result.request_id <= 4294967295 && typeof result.ok === "boolean" && (result.error === void 0 || typeof result.error === "string");
  }
  function pollCommandResults() {
    let results;
    try {
      results = JSON.parse(nativeOps.op_command_poll());
    } catch (error) {
      const failure = new Error(
        `Unable to read engine command responses: ${toError(error).message}`
      );
      rejectPending(failure);
      throw failure;
    }
    if (!Array.isArray(results) || !results.every(isCommandResult)) {
      const failure = new Error("Engine returned malformed command responses");
      rejectPending(failure);
      throw failure;
    }
    for (const result of results) {
      const done = pendingCommands.get(result.request_id);
      if (!done) continue;
      pendingCommands.delete(result.request_id);
      if (result.ok) done(null, result.value);
      else done(new Error(result.error ?? "Engine command failed without an error message"));
    }
  }
  function rejectPending(error) {
    const callbacks = [...pendingCommands.values()];
    pendingCommands.clear();
    for (const done of callbacks) done(error);
  }
  function parseThen(parse, done) {
    return (error, value) => {
      if (error) return deliver(done, error);
      let parsed;
      try {
        parsed = parse(value);
      } catch (parseError) {
        return deliver(done, toError(parseError));
      }
      deliver(done, null, parsed);
    };
  }

  // src/game/player.ts
  var Player = class {
    setSpeed(speed, done) {
      this.setWalkSpeed(speed, done);
    }
    setWalkSpeed(speed, done) {
      validateSpeed(speed, "walk speed");
      enqueueCommand((requestId) => {
        nativeOps.op_player_set_walk_speed(requestId, speed);
      }, done);
    }
    setRunSpeed(speed, done) {
      validateSpeed(speed, "run speed");
      enqueueCommand((requestId) => {
        nativeOps.op_player_set_run_speed(requestId, speed);
      }, done);
    }
  };
  function validateSpeed(speed, name) {
    if (!Number.isFinite(speed) || speed <= 0) {
      throw new RangeError(`Player ${name} must be a finite number greater than zero`);
    }
  }

  // src/game/logger.ts
  var Logger = class {
    info(message) {
      nativeOps.op_log(`[INFO] ${message}`);
    }
    warn(message) {
      nativeOps.op_log(`[WARN] ${message}`);
    }
    error(message) {
      nativeOps.op_log(`[ERROR] ${message}`);
    }
    debug(message) {
      nativeOps.op_log(`[DEBUG] ${message}`);
    }
  };

  // src/game/map.ts
  var MapApi = class {
    load(path, done) {
      validateMapPath(path);
      enqueueCommand((requestId) => {
        nativeOps.op_map_load(requestId, path);
      }, parseThen((value) => parseMapInfo(value, false), done));
    }
    unload(done) {
      enqueueCommand((requestId) => {
        nativeOps.op_map_unload(requestId);
      }, done);
    }
    current(done) {
      enqueueCommand((requestId) => {
        nativeOps.op_map_current(requestId);
      }, parseThen((value) => parseMapInfo(value, true), done));
    }
  };
  function validateMapPath(path) {
    if (typeof path !== "string") {
      throw new TypeError("Map path must be a string");
    }
    if (path.trim().length === 0) {
      throw new TypeError("Map path must not be empty");
    }
  }
  function parseMapInfo(value, nullable) {
    if (value === null && nullable) return null;
    if (typeof value !== "object" || value === null) {
      throw new Error("Engine returned invalid map metadata");
    }
    const info = value;
    const author = info.author ?? null;
    const description = info.description ?? null;
    if (typeof info.name !== "string" || typeof info.version !== "string" || author !== null && typeof author !== "string" || description !== null && typeof description !== "string") {
      throw new Error("Engine returned invalid map metadata");
    }
    return {
      name: info.name,
      version: info.version,
      author,
      description
    };
  }

  // src/game/ui.ts
  var Ui = class {
    loadHud(id, done) {
      enqueueCommand((requestId) => {
        nativeOps.op_ui_load(requestId, id);
      }, parseThen((value) => {
        if (typeof value !== "number" || !Number.isInteger(value) || value <= 0 || value > 4294967295) {
          throw new Error("HUD load returned an invalid instance handle");
        }
        return new HudHandle(id, value);
      }, done));
    }
  };
  var HudHandle = class {
    constructor(id, instanceId) {
      this.id = id;
      this.instanceId = instanceId;
    }
    id;
    instanceId;
    update(values, done) {
      enqueueCommand((requestId) => {
        nativeOps.op_ui_update(
          requestId,
          this.instanceId,
          JSON.stringify(values)
        );
      }, done);
    }
    set(values, done) {
      this.update(values, done);
    }
    setVisible(visible, done) {
      enqueueCommand((requestId) => {
        nativeOps.op_ui_visibility(requestId, this.instanceId, visible);
      }, done);
    }
    show(done) {
      this.setVisible(true, done);
    }
    hide(done) {
      this.setVisible(false, done);
    }
    unload(done) {
      enqueueCommand((requestId) => {
        nativeOps.op_ui_unload(requestId, this.instanceId);
      }, done);
    }
  };

  // src/game/discord.ts
  var Discord = class {
    update_activity(activity, done) {
      enqueueCommand((requestId) => {
        nativeOps.op_discord_update_activity(requestId, activity);
      }, done);
    }
  };

  // src/game/game.ts
  var RSource = class {
    player;
    logger;
    map;
    ui;
    discord;
    constructor() {
      this.player = new Player();
      this.logger = new Logger();
      this.map = new MapApi();
      this.ui = new Ui();
      this.discord = new Discord();
    }
  };
  globalThis.RSource = new RSource();
  Object.defineProperty(globalThis, "__rsourceCommandPoll", { value: pollCommandResults });
})();
