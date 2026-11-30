import {Player} from "./player";
import {Logger} from "./logger";



export class RSource {
    readonly player: Player;
    readonly logger : Logger;

    constructor() {
        this.player = new Player();
        this.logger = new Logger();
    }
}
globalThis.RSource = new RSource();
