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
  function enqueueCommand(send) {
    const requestId = nextId();
    return new Promise((resolve, reject) => {
      pendingCommands.set(requestId, {
        resolve: (value) => resolve(value),
        reject
      });
      try {
        send(requestId);
      } catch (error) {
        pendingCommands.delete(requestId);
        reject(error instanceof Error ? error : new Error(String(error)));
      }
    });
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
        `Unable to read engine command responses: ${error instanceof Error ? error.message : String(error)}`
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
      const pending = pendingCommands.get(result.request_id);
      if (!pending) continue;
      pendingCommands.delete(result.request_id);
      if (result.ok) pending.resolve(result.value);
      else pending.reject(new Error(result.error ?? "Engine command failed without an error message"));
    }
  }
  function rejectPending(error) {
    for (const pending of pendingCommands.values()) pending.reject(error);
    pendingCommands.clear();
  }

  // src/game/player.ts
  var Player = class {
    setSpeed(speed) {
      return this.setWalkSpeed(speed);
    }
    setWalkSpeed(speed) {
      validateSpeed(speed, "walk speed");
      return enqueueCommand((requestId) => {
        nativeOps.op_player_set_walk_speed(requestId, speed);
      });
    }
    setRunSpeed(speed) {
      validateSpeed(speed, "run speed");
      return enqueueCommand((requestId) => {
        nativeOps.op_player_set_run_speed(requestId, speed);
      });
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
    load(path) {
      validateMapPath(path);
      return enqueueCommand((requestId) => {
        nativeOps.op_map_load(requestId, path);
      }).then((value) => parseMapInfo(value, false));
    }
    unload() {
      return enqueueCommand((requestId) => {
        nativeOps.op_map_unload(requestId);
      });
    }
    current() {
      return enqueueCommand((requestId) => {
        nativeOps.op_map_current(requestId);
      }).then((value) => parseMapInfo(value, true));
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
    const author = info.author;
    const description = info.description;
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
    loadHud(id) {
      return enqueueCommand((requestId) => {
        nativeOps.op_ui_load(requestId, id);
      }).then((instanceId) => {
        if (typeof instanceId !== "number") {
          throw new Error("HUD load returned an invalid instance handle");
        }
        return new HudHandle(id, instanceId);
      });
    }
  };
  var HudHandle = class {
    constructor(id, instanceId) {
      this.id = id;
      this.instanceId = instanceId;
    }
    id;
    instanceId;
    update(values) {
      return enqueueCommand((requestId) => {
        nativeOps.op_ui_update(
          requestId,
          this.instanceId,
          JSON.stringify(values)
        );
      });
    }
    set(values) {
      return this.update(values);
    }
    setVisible(visible) {
      return enqueueCommand((requestId) => {
        nativeOps.op_ui_visibility(requestId, this.instanceId, visible);
      });
    }
    show() {
      return this.setVisible(true);
    }
    hide() {
      return this.setVisible(false);
    }
    unload() {
      return enqueueCommand((requestId) => {
        nativeOps.op_ui_unload(requestId, this.instanceId);
      });
    }
  };

  // src/game/game.ts
  var RSource = class {
    player;
    logger;
    map;
    ui;
    constructor() {
      this.player = new Player();
      this.logger = new Logger();
      this.map = new MapApi();
      this.ui = new Ui();
    }
  };
  globalThis.RSource = new RSource();
  Object.defineProperty(globalThis, "__rsourceCommandPoll", { value: pollCommandResults });
})();
