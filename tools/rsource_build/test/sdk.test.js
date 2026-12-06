import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const sentCommands = [];
const commandResults = [];
const loggedMessages = [];

function recordCommand(name, request_id, ...args) {
    sentCommands.push({ name, request_id, args });
}

globalThis.Deno = {
    core: {
        ops: {
            op_command_poll: () => JSON.stringify(commandResults.splice(0)),
            op_log: message => loggedMessages.push(message),
            op_player_set_walk_speed: (...args) =>
                recordCommand("op_player_set_walk_speed", ...args),
            op_player_set_run_speed: (...args) =>
                recordCommand("op_player_set_run_speed", ...args),
            op_map_load: (...args) => recordCommand("op_map_load", ...args),
            op_map_unload: (...args) => recordCommand("op_map_unload", ...args),
            op_map_current: (...args) => recordCommand("op_map_current", ...args),
            op_ui_load: (...args) => recordCommand("op_ui_load", ...args),
            op_ui_update: (...args) => recordCommand("op_ui_update", ...args),
            op_ui_visibility: (...args) =>
                recordCommand("op_ui_visibility", ...args),
            op_ui_unload: (...args) => recordCommand("op_ui_unload", ...args),
            op_discord_update_activity: (...args) =>
                recordCommand("op_discord_update_activity", ...args),
        },
    },
};

await import("../dist/game.bundle.js");

const buildDirectory = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "..",
);

async function completeNext(name, value, error) {
    const command = sentCommands.shift();
    assert.ok(command, `expected a pending ${name} command`);
    assert.equal(command.name, name);

    const result = { request_id: command.request_id, ok: error === undefined };
    if (error !== undefined) result.error = error;
    else if (value !== undefined) result.value = value;
    commandResults.push(result);
    globalThis.__rsourceCommandPoll();
    await Promise.resolve();
    return command;
}

test("logger forwards each severity and player speed commands validate input", async () => {
    const { logger, player } = globalThis.RSource;
    logger.info("ready");
    logger.warn("careful");
    logger.error("failed");
    logger.debug("details");
    assert.deepEqual(loggedMessages, [
        "[INFO] ready",
        "[WARN] careful",
        "[ERROR] failed",
        "[DEBUG] details",
    ]);

    for (const speed of [0, -1, Number.NaN, Number.POSITIVE_INFINITY]) {
        assert.throws(() => player.setWalkSpeed(speed), RangeError);
        assert.throws(() => player.setRunSpeed(speed), RangeError);
    }
    assert.equal(sentCommands.length, 0);

    const walk = player.setSpeed(5);
    const walkCommand = await completeNext(
        "op_player_set_walk_speed",
    );
    assert.deepEqual(walkCommand.args, [5]);
    await walk;

    const run = player.setRunSpeed(8);
    const runCommand = await completeNext(
        "op_player_set_run_speed",
        undefined,
        "engine rejected speed",
    );
    assert.deepEqual(runCommand.args, [8]);
    await assert.rejects(run, /engine rejected speed/);
});

test("Discord activity updates include a request ID and report engine errors", async () => {
    const { discord } = globalThis.RSource;

    let success;
    discord.update_activity("In the game", (error, value) => {
        success = { error, value };
    });
    const command = await completeNext("op_discord_update_activity");
    assert.ok(Number.isInteger(command.request_id) && command.request_id > 0);
    assert.deepEqual(command.args, ["In the game"]);
    assert.equal(success.error, null);
    assert.equal(success.value, undefined);

    let failure;
    discord.update_activity("Another activity", error => {
        failure = error;
    });
    const failedCommand = await completeNext(
        "op_discord_update_activity",
        undefined,
        "Discord integration is not active",
    );
    assert.deepEqual(failedCommand.args, ["Another activity"]);
    assert.match(failure.message, /Discord integration is not active/);
});

test("map API validates paths and handles load, current, and unload responses", async () => {
    const { map } = globalThis.RSource;
    assert.throws(() => map.load("  "), TypeError);
    assert.equal(sentCommands.length, 0);

    const metadata = {
        name: "Arena",
        version: "1.0",
        author: null,
        description: "Test map",
    };
    const load = map.load("maps/arena.rsmap");
    const loadCommand = await completeNext("op_map_load", metadata);
    assert.deepEqual(loadCommand.args, ["maps/arena.rsmap"]);
    assert.deepEqual(await load, metadata);

    const current = map.current();
    await completeNext("op_map_current", null);
    assert.equal(await current, null);

    const unload = map.unload();
    await completeNext("op_map_unload");
    await unload;

    const invalidMetadata = map.current();
    await completeNext("op_map_current", { name: "invalid" });
    await assert.rejects(invalidMetadata, /invalid map metadata/);
});

test("HUD API loads handles and supports bindings, visibility, and unloading", async () => {
    const { ui } = globalThis.RSource;
    const loading = ui.loadHud("combat");
    const loadCommand = await completeNext("op_ui_load", 42);
    assert.deepEqual(loadCommand.args, ["combat"]);
    const hud = await loading;
    assert.equal(hud.id, "combat");

    const values = { health: 75, active: true, nested: { score: 9 } };
    const update = hud.update(values);
    const updateCommand = await completeNext("op_ui_update");
    assert.equal(updateCommand.args[0], 42);
    assert.deepEqual(JSON.parse(updateCommand.args[1]), values);
    await update;

    const set = hud.set({ health: 80 });
    const setCommand = await completeNext("op_ui_update");
    assert.equal(setCommand.args[0], 42);
    assert.deepEqual(JSON.parse(setCommand.args[1]), { health: 80 });
    await set;

    for (const [action, expected] of [
        [() => hud.show(), true],
        [() => hud.hide(), false],
        [() => hud.setVisible(true), true],
    ]) {
        const visibility = action();
        const command = await completeNext("op_ui_visibility");
        assert.deepEqual(command.args, [42, expected]);
        await visibility;
    }

    const unload = hud.unload();
    const unloadCommand = await completeNext("op_ui_unload");
    assert.deepEqual(unloadCommand.args, [42]);
    await unload;

    const invalidHandle = ui.loadHud("broken");
    await completeNext("op_ui_load", "not-a-number");
    await assert.rejects(invalidHandle, /invalid instance handle/);
});

test("builder creates a script tsconfig with SDK types and preserves user configs", async () => {
    const scriptsDirectory = await mkdtemp(
        path.join(os.tmpdir(), "rsource-game-scripts-"),
    );
    const scriptPath = path.join(scriptsDirectory, "game.ts");
    const configPath = path.join(scriptsDirectory, "tsconfig.json");

    try {
        await writeFile(
            scriptPath,
            'globalThis.onStart = () => RSource.logger.info("typed");\n',
        );
        execFileSync(
            process.execPath,
            ["src/index.ts", "--script", scriptPath],
            { cwd: buildDirectory },
        );

        const generated = JSON.parse(await readFile(configPath, "utf8"));
        assert.equal(generated.compilerOptions.allowJs, true);
        assert.equal(generated.compilerOptions.checkJs, false);
        assert.ok(generated.include.includes("**/*.ts"));
        assert.ok(generated.include.includes("**/*.js"));
        assert.equal(
            path.resolve(scriptsDirectory, generated.include[2]),
            path.join(buildDirectory, "dist/types/global.d.ts"),
        );

        const existingConfig = '{"compilerOptions":{"strict":false}}\n';
        await writeFile(configPath, existingConfig);
        execFileSync(
            process.execPath,
            ["src/index.ts", "--script", scriptPath],
            { cwd: buildDirectory },
        );
        assert.equal(await readFile(configPath, "utf8"), existingConfig);
    } finally {
        await rm(scriptsDirectory, { recursive: true, force: true });
    }
});
