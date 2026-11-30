import {Player} from "./player";
import {Logger} from "./logger";
import {pollUiCommands, Ui} from "./ui";



export class RSource {
    readonly player: Player;
    readonly logger : Logger;
    readonly ui: Ui;

    constructor() {
        this.player = new Player();
        this.logger = new Logger();
        this.ui = new Ui();
    }
}
globalThis.RSource = new RSource();
Object.defineProperty(globalThis, "__rsourceUiPoll", { value: pollUiCommands });
