import { Player } from "./player";
import { Logger } from "./logger";
import { pollCommandResults } from "./commands";
import { MapApi } from "./map";
import { Ui } from "./ui";
import {Discord} from "./discord";



export class RSource {
    readonly player: Player;
    readonly logger: Logger;
    readonly map: MapApi;
    readonly ui: Ui;
    readonly discord : Discord;


    constructor() {
        this.player = new Player();
        this.logger = new Logger();
        this.map = new MapApi();
        this.ui = new Ui();
        this.discord = new Discord();
    }
}
globalThis.RSource = new RSource();
Object.defineProperty(globalThis, "__rsourceCommandPoll", { value: pollCommandResults });
