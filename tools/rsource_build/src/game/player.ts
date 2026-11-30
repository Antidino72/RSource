
export class Player {
    // Health
    private _health: number = 100;
    private _maxHealth: number = 100;

    // Defense
    private _armor: number = 0;
    private _maxArmor: number = 100;

    // Movement
    private _speed: number = 5;
    private _jumpForce: number = 5;
    private _stamina: number = 100;
    private _maxStamina: number = 100;

    // Getters
    get health(): number {
        return this._health;
    }

    get maxHealth(): number {
        return this._maxHealth;
    }

    get armor(): number {
        return this._armor;
    }

    get speed(): number {
        return this._speed;
    }

    get jumpForce(): number {
        return this._jumpForce;
    }

    get stamina(): number {
        return this._stamina;
    }

    get isAlive(): boolean {
        return this._health > 0;
    }

    // Health management
    takeDamage(amount: number): void {
        if (amount <= 0 || !this.isAlive) return;

        const absorbed = Math.min(this._armor, amount);
        this._armor -= absorbed;

        const remainingDamage = amount - absorbed;
        this._health = Math.max(0, this._health - remainingDamage);
    }

    heal(amount: number): void {
        if (amount <= 0 || !this.isAlive) return;

        this._health = Math.min(
            this._maxHealth,
            this._health + amount
        );
    }

    // Armor management
    addArmor(amount: number): void {
        if (amount <= 0) return;

        this._armor = Math.min(
            this._maxArmor,
            this._armor + amount
        );
    }

    // Stamina management
    consumeStamina(amount: number): boolean {
        if (amount <= 0 || amount > this._stamina) {
            return false;
        }

        this._stamina -= amount;
        return true;
    }

    restoreStamina(amount: number): void {
        if (amount <= 0) return;

        this._stamina = Math.min(
            this._maxStamina,
            this._stamina + amount
        );
    }
}
