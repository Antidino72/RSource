
import { build } from "esbuild";
import { copyFile, mkdir, writeFile } from "node:fs/promises";
import process from "node:process";
import ts from "typescript";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const entryPoint = path.join(root, "src/game/game.ts");
const output = path.join(root, "dist/game.bundle.js");

function reportDiagnostics(diagnostics: readonly ts.Diagnostic[]): void {
    console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics, {
        getCurrentDirectory: ts.sys.getCurrentDirectory,
        getCanonicalFileName: filePath => filePath,
        getNewLine: () => ts.sys.newLine,
    }));
}

async function ensureScriptTsConfig(
    scriptsDirectory: string,
    declarationFile: string,
): Promise<void> {
    await mkdir(scriptsDirectory, { recursive: true });

    const configPath = path.join(scriptsDirectory, "tsconfig.json");
    if (ts.sys.fileExists(configPath)) {
        console.log(`[RSource Build] Preserving existing script config: ${configPath}`);
        return;
    }

    const declarationPath = path.relative(scriptsDirectory, declarationFile)
        .split(path.sep)
        .join("/");
    const scriptConfig = {
        compilerOptions: {
            target: "ES2022",
            module: "ESNext",
            moduleResolution: "Bundler",
            strict: true,
            allowJs: true,
            checkJs: false,
            noEmit: true,
            skipLibCheck: true,
        },
        include: ["**/*.js", "**/*.ts", declarationPath],
    };

    await writeFile(configPath, `${JSON.stringify(scriptConfig, null, 2)}\n`, {
        flag: "wx",
    });
    console.log(`[RSource Build] Created script config: ${configPath}`);
}

async function main(): Promise<void> {
    console.log("[RSource Build] Type checking...");

    const configPath = ts.findConfigFile(
        root,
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
        root
    );
    if (config.errors.length > 0) {
        reportDiagnostics(config.errors);
        throw new Error("Invalid TypeScript compiler configuration");
    }

    const declarationDir = path.join(root, "dist/types");
    const program = ts.createProgram(config.fileNames, {
        ...config.options,
        noEmit: false,
        emitDeclarationOnly: true,
        declaration: true,
        declarationDir,
    });

    const diagnostics = ts.getPreEmitDiagnostics(program);

    if (diagnostics.length > 0) {
        reportDiagnostics(diagnostics);
        throw new Error("Type checking failed");
    }

    const emitResult = program.emit();
    if (emitResult.diagnostics.length > 0) {
        reportDiagnostics(emitResult.diagnostics);
    }
    if (emitResult.emitSkipped || emitResult.diagnostics.some(
        diagnostic => diagnostic.category === ts.DiagnosticCategory.Error,
    )) {
        throw new Error("Type declaration generation failed");
    }

    await mkdir(declarationDir, { recursive: true });
    await copyFile(
        path.join(root, "src/types/global.d.ts"),
        path.join(declarationDir, "global.d.ts"),
    );

    const scriptOption = process.argv.indexOf("--script");
    let scriptPath: string | undefined;
    if (scriptOption >= 0) {
        const scriptArgument = process.argv[scriptOption + 1];
        if (!scriptArgument) {
            throw new Error("Expected a TypeScript file path after --script");
        }

        scriptPath = path.resolve(process.cwd(), scriptArgument);
        if (path.extname(scriptPath) !== ".ts") {
            throw new Error(`Game script must be a .ts file: ${scriptPath}`);
        }
        if (!ts.sys.fileExists(scriptPath)) {
            throw new Error(`Game script does not exist: ${scriptPath}`);
        }
    }

    const scriptsDirectory = scriptPath
        ? path.dirname(scriptPath)
        : path.resolve(root, "../../scripts");
    await ensureScriptTsConfig(
        scriptsDirectory,
        path.join(declarationDir, "global.d.ts"),
    );

    console.log("[RSource Build] Bundling...");

    await build({
        entryPoints: [entryPoint],
        outfile: output,
        bundle: true,
        format: "iife",
        platform: "neutral",
        target: "es2022",
    });

    if (scriptPath) {
        console.log(`[RSource Build] Type checking game script: ${scriptPath}`);
        const { rootDir: _rootDir, declarationDir: _declarationDir, ...gameCompilerOptions } =
            config.options;
        const gameProgram = ts.createProgram({
            rootNames: [scriptPath, path.join(declarationDir, "global.d.ts")],
            options: {
                ...gameCompilerOptions,
                noEmit: true,
                declaration: false,
                emitDeclarationOnly: false,
            },
        });
        const gameDiagnostics = ts.getPreEmitDiagnostics(gameProgram);
        if (gameDiagnostics.length > 0) {
            reportDiagnostics(gameDiagnostics);
            throw new Error("Game script type checking failed");
        }

        const gameOutput = scriptPath.slice(0, -".ts".length) + ".js";
        await build({
            entryPoints: [scriptPath],
            outfile: gameOutput,
            bundle: true,
            format: "esm",
            platform: "neutral",
            target: "es2022",
        });
        console.log(`[RSource Build] Game script: ${gameOutput}`);
    }

    console.log(`[RSource Build] Bundle: ${output}`);
    console.log(`[RSource Build] Type declarations: ${declarationDir}`);
}

main().catch((error: unknown) => {
    console.error("[RSource Build] Build failed:", error);
    process.exitCode = 1;
});
