import { exec } from "child_process";
import { NextRequest, NextResponse } from "next/server";
import path from "path";
import { promisify } from "util";

const execAsync = promisify(exec);

const BINARY_MAP: Record<string, string> = {
  clean: "clean.exe",
  purge: "purge.exe",
  destroy: "destroy.exe",
  "clean-lite": "clean-lite.exe",
  "purge-lite": "purge-lite.exe",
  "destroy-lite": "destroy-lite.exe",
};

const TARGET_PATH = "C:\\Users\\pavit\\Desktop\\test";

export async function POST(request: NextRequest) {
  try {
    const { mode } = await request.json();

    if (!mode || !BINARY_MAP[mode]) {
      return NextResponse.json({ error: "Invalid mode" }, { status: 400 });
    }

    const binaryName = BINARY_MAP[mode];
    const binaryPath = path.join(process.cwd(), "..", "prototype", "target", "release", binaryName);

    // Execute the wipe command
    const command = `"${binaryPath}" "${TARGET_PATH}"`;
    const { stdout, stderr } = await execAsync(command);
    // Print logs to backend terminal
    if (stdout) console.log(`[WIPE STDOUT]:\n${stdout}`);
    if (stderr) console.error(`[WIPE STDERR]:\n${stderr}`);

    return NextResponse.json({
      message: `Wiping completed using ${mode}`,
      stdout,
      stderr,
    });
  } catch (error) {
    return NextResponse.json(
      {
        error: error instanceof Error ? error.message : "Unknown error during wipe",
      },
      { status: 500 }
    );
  }
}
