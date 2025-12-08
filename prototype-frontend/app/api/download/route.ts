import fs from "fs";
import { NextRequest, NextResponse } from "next/server";
import path from "path";

const BINARY_MAP: Record<string, string> = {
  clean: "clean.exe",
  purge: "purge.exe",
  destroy: "destroy.exe",
  "clean-lite": "clean-lite.exe",
  "purge-lite": "purge-lite.exe",
  "destroy-lite": "destroy-lite.exe",
};

export async function GET(request: NextRequest) {
  const { searchParams } = new URL(request.url);
  const mode = searchParams.get("mode");

  if (!mode || !BINARY_MAP[mode]) {
    return NextResponse.json({ error: "Invalid mode" }, { status: 400 });
  }

  const binaryName = BINARY_MAP[mode];
  const binaryPath = path.join(process.cwd(), "..", "prototype", "target", "release", binaryName);

  if (!fs.existsSync(binaryPath)) {
    return NextResponse.json(
      { error: `Binary not found: ${binaryName}. Please build the Rust workspace first.` },
      { status: 404 }
    );
  }

  const buffer = fs.readFileSync(binaryPath);
  return new NextResponse(buffer, {
    headers: {
      "Content-Type": "application/octet-stream",
      "Content-Disposition": `attachment; filename="${binaryName}"`,
    },
  });
}
