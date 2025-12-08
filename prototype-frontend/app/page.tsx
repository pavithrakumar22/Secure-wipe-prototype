"use client";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { useState } from "react";

const WIPE_MODES = [
  { value: "clean", label: "CLEAN (Basic Delete)" },
  { value: "purge", label: "PURGE (Secure Delete)" },
  { value: "destroy", label: "DESTROY (Aggressive)" },
  { value: "clean-lite", label: "CLEAN-LITE (Demo: Recycle Bin)" },
  { value: "purge-lite", label: "PURGE-LITE (Demo: Overwrite + Recycle)" },
  { value: "destroy-lite", label: "DESTROY-LITE (Demo: Multi-pass + Recycle)" },
];

export default function Home() {
  const [selectedMode, setSelectedMode] = useState<string>("");
  const [status, setStatus] = useState<string>("");
  const [loading, setLoading] = useState(false);
  const [downloaded, setDownloaded] = useState(false);

  const handleDownload = async () => {
    if (!selectedMode) {
      setStatus("Please select a wiping mode first.");
      return;
    }

    setLoading(true);
    setStatus("Downloading binary...");

    try {
      const downloadRes = await fetch(`/api/download?mode=${selectedMode}`);
      if (!downloadRes.ok) {
        throw new Error("Failed to download binary");
      }
      const blob = await downloadRes.blob();
      const url = window.URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${selectedMode}.exe`;
      document.body.appendChild(a);
      a.click();
      a.remove();
      window.URL.revokeObjectURL(url);

      setStatus(`✓ Binary downloaded: ${selectedMode}.exe. Click "Start Wiping" to execute.`);
      setDownloaded(true);
    } catch (error) {
      setStatus(`✗ Download Error: ${error instanceof Error ? error.message : "Unknown error"}`);
    } finally {
      setLoading(false);
    }
  };

  const handleStartWiping = async () => {
    if (!selectedMode) {
      setStatus("Please select a wiping mode first.");
      return;
    }

    setLoading(true);
    setStatus("Executing wipe...");

    try {
      const wipeRes = await fetch("/api/wipe", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ mode: selectedMode }),
      });

      const data = await wipeRes.json();
      if (wipeRes.ok) {
        setStatus(`✓ ${data.message}`);
      } else {
        setStatus(`✗ Error: ${data.error}`);
      }
    } catch (error) {
      setStatus(`✗ Error: ${error instanceof Error ? error.message : "Unknown error"}`);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="min-h-screen flex items-center justify-center p-8 bg-white">
      <Card className="w-full max-w-md border-black">
        <CardHeader>
          <CardTitle className="text-2xl font-bold text-black">Secure Wipe Prototype</CardTitle>
          <CardDescription className="text-gray-700">
            Select a wiping mode and start the process. Target: <code className="font-mono text-sm">C:\Users\pavit\Desktop\test</code>
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="space-y-2">
            <label className="text-sm font-medium text-black">Wiping Mode</label>
            <Select value={selectedMode} onValueChange={setSelectedMode}>
              <SelectTrigger className="border-black">
                <SelectValue placeholder="Choose a mode..." />
              </SelectTrigger>
              <SelectContent>
                {WIPE_MODES.map((mode) => (
                  <SelectItem key={mode.value} value={mode.value}>
                    {mode.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>

          <div className="flex gap-2">
            <Button
              onClick={handleDownload}
              disabled={loading || !selectedMode}
              className="flex-1 bg-black text-white hover:bg-gray-800 disabled:bg-gray-300 disabled:text-gray-500"
            >
              {loading && !downloaded ? "Downloading..." : "Download Binary"}
            </Button>

            <Button
              onClick={handleStartWiping}
              disabled={loading || !downloaded}
              className="flex-1 bg-black text-white hover:bg-gray-800 disabled:bg-gray-300 disabled:text-gray-500"
            >
              {loading && downloaded ? "Wiping..." : "Start Wiping"}
            </Button>
          </div>

          {status && (
            <div className="p-3 rounded border border-black bg-gray-50 text-sm text-black">
              {status}
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
