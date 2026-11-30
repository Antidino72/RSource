"use strict";
(() => {
  // src/game/player.ts
  var Player = class {
    // Health
    _health = 100;
    _maxHealth = 100;
    // Defense
    _armor = 0;
    _maxArmor = 100;
    // Movement
    _speed = 5;
    _jumpForce = 5;
    _stamina = 100;
    _maxStamina = 100;
    // Getters
    get health() {
      return this._health;
    }
    get maxHealth() {
      return this._maxHealth;
    }
    get armor() {
      return this._armor;
    }
    get speed() {
      return this._speed;
    }
    get jumpForce() {
      return this._jumpForce;
    }
    get stamina() {
      return this._stamina;
    }
    get isAlive() {
      return this._health > 0;
    }
    // Health management
    takeDamage(amount) {
      if (amount <= 0 || !this.isAlive) return;
      const absorbed = Math.min(this._armor, amount);
      this._armor -= absorbed;
      const remainingDamage = amount - absorbed;
      this._health = Math.max(0, this._health - remainingDamage);
    }
    heal(amount) {
      if (amount <= 0 || !this.isAlive) return;
      this._health = Math.min(
        this._maxHealth,
        this._health + amount
      );
    }
    // Armor management
    addArmor(amount) {
      if (amount <= 0) return;
      this._armor = Math.min(
        this._maxArmor,
        this._armor + amount
      );
    }
    // Stamina management
    consumeStamina(amount) {
      if (amount <= 0 || amount > this._stamina) {
        return false;
      }
      this._stamina -= amount;
      return true;
    }
    restoreStamina(amount) {
      if (amount <= 0) return;
      this._stamina = Math.min(
        this._maxStamina,
        this._stamina + amount
      );
    }
  };

  // src/game/logger.ts
  var Logger = class {
    log(message) {
      Deno.core.ops.op_log("[Log]" + message);
    }
    warn(message) {
      Deno.core.ops.op_log("[Warn]" + message);
    }
    error(message) {
      Deno.core.ops.op_log("[Error]" + message);
    }
  };

  // src/game/ui.ts
  var nativeUiOps = Deno.core.ops;
  var nextRequestId = 1;
  var pendingRequests = /* @__PURE__ */ new Map();
  function enqueue(send) {
    const requestId = nextRequestId++;
    return new Promise((resolve, reject) => {
      pendingRequests.set(requestId, {
        resolve: (value) => resolve(value),
        reject
      });
      try {
        send(requestId);
      } catch (error) {
        pendingRequests.delete(requestId);
        reject(error instanceof Error ? error : new Error(String(error)));
      }
    });
  }
  function pollUiCommands() {
    const results = JSON.parse(nativeUiOps.op_ui_poll());
    for (const result of results) {
      const pending = pendingRequests.get(result.request_id);
      if (!pending) continue;
      pendingRequests.delete(result.request_id);
      if (result.ok) pending.resolve(result.value);
      else pending.reject(new Error(result.error ?? "HUD command failed"));
    }
  }
  var Ui = class {
    loadHud(id) {
      return enqueue((requestId) => {
        nativeUiOps.op_ui_load(requestId, id);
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
      return enqueue((requestId) => {
        nativeUiOps.op_ui_update(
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
      return enqueue((requestId) => {
        nativeUiOps.op_ui_visibility(requestId, this.instanceId, visible);
      });
    }
    show() {
      return this.setVisible(true);
    }
    hide() {
      return this.setVisible(false);
    }
    unload() {
      return enqueue((requestId) => {
        nativeUiOps.op_ui_unload(requestId, this.instanceId);
      });
    }
  };

  // src/game/game.ts
  var RSource = class {
    player;
    logger;
    ui;
    constructor() {
      this.player = new Player();
      this.logger = new Logger();
      this.ui = new Ui();
    }
  };
  globalThis.RSource = new RSource();
  Object.defineProperty(globalThis, "__rsourceUiPoll", { value: pollUiCommands });
})();
