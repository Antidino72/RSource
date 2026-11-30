
import { build } from "esbuild";
import { execFileSync } from "node:child_process";
import process from "node:process";
import ts from "typescript";
import path from "path"
const root = process.cwd();



const entryPoint = path.resolve(root, "src/game/game.ts");
const output = path.resolve(root, "dist/game.bundle.js");
async function main(): Promise<void> {
    console.log("[RSource Build] Type checking...");

    const configPath = ts.findConfigFile(
        process.cwd(),
        ts.sys.fileExists,
        "tsconfig.json"
    );

    if (!configPath) {
        throw new Error("tsconfig.json not found");
    }

    const configFile = ts.readConfigFile(configPath, ts.sys.readFile);

    if (configFile.error) {
        throw new Error(ts.flattenDiagnosticMessageText(
            configFile.error.messageText,
            "\n"
        ));
    }

    const config = ts.parseJsonConfigFileContent(
        configFile.config,
        ts.sys,
        process.cwd()
    );

    const program = ts.createProgram(
        config.fileNames,
        config.options
    );

    const diagnostics = ts.getPreEmitDiagnostics(program);

    if (diagnostics.length > 0) {
        console.error(ts.formatDiagnosticsWithColorAndContext(
            diagnostics,
            {
                getCurrentDirectory: ts.sys.getCurrentDirectory,
                getCanonicalFileName: path => path,
                getNewLine: () => ts.sys.newLine
            }
        ));

        throw new Error("Type checking failed");
    }

    console.log("[RSource Build] Bundling...");

    await build({
        entryPoints: [entryPoint],
        outfile: output,
        bundle: true,
        format: "iife",
        platform: "neutral",
        target: "es2022",

    });

    console.log("[RSource Build] Build completed!");
}

main().catch((error: unknown) => {
    console.error("[RSource Build] Build failed:", error);
    process.exitCode = 1;
});
