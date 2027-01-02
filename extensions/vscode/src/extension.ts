import { join } from "node:path";
import { commands, type ExtensionContext, window, workspace } from "vscode";
import { LanguageClient, type LanguageClientOptions, type ServerOptions } from "vscode-languageclient/node";
import { BINARY, resolveServer } from "./server.ts";

let client: LanguageClient | undefined;

async function start(context: ExtensionContext): Promise<void> {
  const settings = workspace.getConfiguration("mdrs");
  const version: string = context.extension.packageJSON.mdrsServerVersion;
  const executable = process.platform === "win32" ? `${BINARY}.exe` : BINARY;

  const { path, source } = await window.withProgress(
    { location: { viewId: "explorer" }, title: `Preparing ${BINARY} ${version}` },
    () =>
      resolveServer({
        configured: settings.get<string>("server.path") || undefined,
        bundled: join(context.extensionPath, "server", executable),
        cacheDir: join(context.globalStorageUri.fsPath, "server"),
        version,
        platform: process.platform,
        arch: process.arch,
      }),
  );

  const output = window.createOutputChannel("MDRS Language Server", { log: true });
  output.info(`Using ${path} (${source})`);

  const run = { command: path, args: ["--stdio"] };
  const serverOptions: ServerOptions = { run, debug: run };
  const clientOptions: LanguageClientOptions = {
    documentSelector: [{ language: "mdrs" }],
    outputChannel: output,
  };
  client = new LanguageClient("mdrs", "MDRS Language Server", serverOptions, clientOptions);
  await client.start();
}

export async function activate(context: ExtensionContext): Promise<void> {
  context.subscriptions.push(
    commands.registerCommand("mdrs.restartServer", async () => {
      await client?.stop();
      client = undefined;
      await start(context);
    }),
    workspace.onDidChangeConfiguration(async (event) => {
      if (event.affectsConfiguration("mdrs.server.path")) await commands.executeCommand("mdrs.restartServer");
    }),
  );
  try {
    await start(context);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    const choice = await window.showErrorMessage(`MDRS: ${message}`, "Open Settings");
    if (choice) await commands.executeCommand("workbench.action.openSettings", "mdrs.server.path");
  }
}

export async function deactivate(): Promise<void> {
  await client?.stop();
}
