import { Player } from "./player";
import { Logger } from "./logger";
import { MapApi } from "./map";
import { Ui } from "./ui";
import { Discord } from "./discord";
export declare class RSource {
    readonly player: Player;
    readonly logger: Logger;
    readonly map: MapApi;
    readonly ui: Ui;
    readonly discord: Discord;
    constructor();
}
