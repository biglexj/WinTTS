#!/usr/bin/env bun
import { publishRelease } from "../../Scripts/releases/aurora-publisher.ts";
import { readFileSync } from "node:fs";
import { resolve, join } from "node:path";

const root = resolve(import.meta.dir, "..");

function readCargoVersion(path: string): string {
    const raw = readFileSync(path, "utf-8");
    const match = raw.match(/\[package\][^]*?version\s*=\s*"([^"]+)"/);
    if (!match) throw new Error(`No se pudo leer la versión desde ${path}`);
    return match[1];
}

async function run(cmd: string[], cwd = root): Promise<number> {
    const child = Bun.spawn(cmd, { cwd, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
    return (await child.exited) ?? 0;
}

const appVersion = readCargoVersion(join(root, "Cargo.toml"));
const appName = "WinTTS";

const help = `WinTTS: mise <dev|build|check|test|release|publish> [opciones]
  dev      Ejecutar en modo desarrollo (Rust + GPUI).
  build    Compilar binario de escritorio en modo Release (cargo build --release).
  check    Verificar compilación Rust (cargo check).
  test     Ejecutar las pruebas unitarias (cargo test --lib).
  release  Generar instalador oficial Inno Setup (.exe) y paquete Store (.msix) en release/.
  publish  [github|all] Publicar en GitHub y sincronizar ficha en Aurora.
  --plan   Mostrar los comandos o el plan sin ejecutar acciones ni escribir.
  --check  Para publish: verificar requisitos locales y remotos sin escribir.
  --resume Para publish: continuar un borrador existente o sincronizar ficha.
`;

export async function main(args = Bun.argv.slice(2)): Promise<number> {
    const [action, ...rest] = args;
    if (!action || action === "--help" || rest.includes("--help")) {
        console.log(help);
        return 0;
    }

    const legacySelector = [action, ...rest].find((arg) =>
        ["tauri", "wpf", "dotnet", "kmp", "compose", "react"].includes(arg.toLowerCase()),
    );
    if (legacySelector) {
        throw new Error(
            `El stack '${legacySelector}' ya no convive en esta rama. La interfaz Tauri v2 + React se conserva en la rama histórica 'v-tauri'.`,
        );
    }

    const isPlan = rest.includes("--plan");

    if (action === "dev") {
        const cmd = ["cargo", "run"];
        console.log(`dev ${appName}\nDirectorio: ${root}\nComando: ${cmd.join(" ")}`);
        if (isPlan) return 0;
        return run(cmd);
    }

    if (action === "build") {
        const cmd = ["cargo", "build", "--release"];
        console.log(`build ${appName}\nDirectorio: ${root}\nComando: ${cmd.join(" ")}`);
        if (isPlan) return 0;
        return run(cmd);
    }

    if (action === "check") {
        const cmd = ["cargo", "check"];
        console.log(`check ${appName}\nDirectorio: ${root}\nComando: ${cmd.join(" ")}`);
        if (isPlan) return 0;
        const code = await run(cmd);
        if (code !== 0) {
            throw new Error(`Fallo en cargo check (código ${code})`);
        }
        return 0;
    }

    if (action === "test") {
        const cmd = ["cargo", "test", "--lib"];
        console.log(`test ${appName}\nDirectorio: ${root}\nComando: ${cmd.join(" ")}`);
        if (isPlan) return 0;
        const code = await run(cmd);
        if (code !== 0) {
            throw new Error(`Fallo en las pruebas unitarias (código ${code})`);
        }
        return 0;
    }

    if (action === "release") {
        const psArgs = [
            "powershell",
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            "./scripts/build-release.ps1",
            "-Version",
            appVersion,
        ];
        console.log(`release ${appName}\nDirectorio: ${root}\nComando: ${psArgs.join(" ")}`);
        if (isPlan) return 0;
        return run(psArgs);
    }

    if (action === "publish") {
        const escapedVersion = appVersion.replaceAll(".", "\\.");
        return publishRelease(
            {
                slug: "wintts",
                appName: "WinTTS",
                repository: "biglexj/WinTTS",
                version: appVersion,
                versionCode: 20001,
                projectRoot: root,
                primaryAssetPattern: new RegExp(`^WinTTS-Setup-${escapedVersion}\\.exe$`, "i"),
                additionalAssetPatterns: [new RegExp(`^WinTTS-Windows-x64-${escapedVersion}\\.msix$`, "i")],
                build: async (planOnly) => {
                    const psArgs = [
                        "powershell",
                        "-NoProfile",
                        "-ExecutionPolicy",
                        "Bypass",
                        "-File",
                        "./scripts/build-release.ps1",
                        "-Version",
                        appVersion,
                    ];
                    if (planOnly) return 0;
                    return run(psArgs);
                },
            },
            rest,
        );
    }

    throw new Error(
        `Acción desconocida: ${action}. Usa mise dev, mise build, mise check, mise test, mise release o mise publish.`,
    );
}

if (import.meta.main) {
    const args = process.env.MISE_TASK_NAME
        ? [process.env.MISE_TASK_NAME, ...Bun.argv.slice(2)]
        : Bun.argv.slice(2);
    try {
        process.exit(await main(args));
    } catch (err: any) {
        console.error(err?.message ?? err);
        process.exit(1);
    }
}
