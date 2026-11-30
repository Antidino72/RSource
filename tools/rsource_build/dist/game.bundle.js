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

  // src/game/game.ts
  var RSource = class {
    player;
    logger;
    constructor() {
      this.player = new Player();
      this.logger = new Logger();
    }
  };
  globalThis.RSource = new RSource();
})();
