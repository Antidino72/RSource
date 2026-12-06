declare namespace Deno {
    namespace core {
        const ops: {
            op_log(message: string): void;
            op_player_set_walk_speed(requestId: number, speed: number): void;
            op_player_set_run_speed(requestId: number, speed: number): void;
            op_map_load(requestId: number, path: string): void;
            op_map_unload(requestId: number): void;
            op_map_current(requestId: number): void;
            op_ui_load(requestId: number, hudId: string): void;
            op_ui_update(requestId: number, instanceId: number, values: string): void;
            op_ui_visibility(requestId: number, instanceId: number, visible: boolean): void;
            op_ui_unload(requestId: number, instanceId: number): void;
            op_command_poll(): string;
            op_discord_update_activity(requestId: number, activity: string): void;
        };
    }
}
