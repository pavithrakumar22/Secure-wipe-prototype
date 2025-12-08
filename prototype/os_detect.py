#!/usr/bin/env python3
"""
OS Detection Script for Secure Wipe Package

This script detects the operating system and executes the appropriate
Rust wiping engine binary for the detected platform.
"""

import os
import sys
import platform
import subprocess
import json
from pathlib import Path


def detect_os():
    """Detect the current operating system"""
    system = platform.system().lower()
    
    os_info = {
        "system": system,
        "release": platform.release(),
        "version": platform.version(),
        "machine": platform.machine(),
        "processor": platform.processor()
    }
    
    if system == "windows":
        os_info["type"] = "Windows"
        os_info["binary"] = "wipe_engine.exe"
    elif system == "linux":
        os_info["type"] = "Linux"
        os_info["binary"] = "wipe_engine"
    elif system == "darwin":
        os_info["type"] = "macOS"
        os_info["binary"] = "wipe_engine"
    else:
        os_info["type"] = "Unknown"
        os_info["binary"] = None
    
    return os_info


def find_binary(binary_name):
    """Find the wipe engine binary in the current directory"""
    current_dir = Path(__file__).parent
    binary_path = current_dir / binary_name
    
    if binary_path.exists():
        return binary_path
    
    return None


def execute_wipe_engine(binary_path, target_folder):
    """Execute the Rust wiping engine"""
    try:
        # Make binary executable on Unix-like systems
        if platform.system().lower() != "windows":
            os.chmod(binary_path, 0o755)
        
        # Execute the wiping engine
        result = subprocess.run(
            [str(binary_path), target_folder],
            capture_output=True,
            text=True,
            check=True
        )
        
        return {
            "success": True,
            "stdout": result.stdout,
            "stderr": result.stderr,
            "exit_code": result.returncode
        }
    
    except subprocess.CalledProcessError as e:
        return {
            "success": False,
            "stdout": e.stdout,
            "stderr": e.stderr,
            "exit_code": e.returncode,
            "error": str(e)
        }
    except Exception as e:
        return {
            "success": False,
            "error": str(e)
        }


def main():
    """Main execution function"""
    print("=" * 60)
    print("Secure Wipe - OS Detection & Execution")
    print("=" * 60)
    print()
    
    # Detect OS
    print("[1/4] Detecting operating system...")
    os_info = detect_os()
    print(f"      Detected: {os_info['type']} ({os_info['system']})")
    print(f"      Release: {os_info['release']}")
    print(f"      Architecture: {os_info['machine']}")
    print()
    
    # Check if OS is supported
    if os_info["binary"] is None:
        print("[ERROR] Unsupported operating system!")
        sys.exit(1)
    
    # Find binary
    print("[2/4] Locating wipe engine binary...")
    binary_path = find_binary(os_info["binary"])
    
    if binary_path is None:
        print(f"[ERROR] Binary '{os_info['binary']}' not found!")
        sys.exit(1)
    
    print(f"      Found: {binary_path}")
    print()
    
    # Get target folder
    print("[3/4] Preparing to wipe...")
    if len(sys.argv) > 1:
        target_folder = sys.argv[1]
    else:
        target_folder = input("      Enter folder path to wipe: ").strip()
    
    if not os.path.exists(target_folder):
        print(f"[ERROR] Target folder does not exist: {target_folder}")
        sys.exit(1)
    
    print(f"      Target: {target_folder}")
    print()
    
    # Confirm action
    print("⚠️  WARNING: This action cannot be undone!")
    confirm = input("      Type 'WIPE' to confirm: ").strip()
    
    if confirm != "WIPE":
        print("[CANCELLED] Operation cancelled by user.")
        sys.exit(0)
    
    print()
    
    # Execute wiping
    print("[4/4] Starting wipe operation...")
    result = execute_wipe_engine(binary_path, target_folder)
    
    if result["success"]:
        print("✓ Wipe operation completed successfully!")
        print()
        print("Output:")
        print(result["stdout"])
        
        # Save log
        log_file = Path(__file__).parent / "wipe_log.json"
        with open(log_file, "w") as f:
            json.dump({
                "os_info": os_info,
                "target": target_folder,
                "result": result,
                "timestamp": platform.time()
            }, f, indent=2)
        
        print(f"\nLog saved to: {log_file}")
    else:
        print("✗ Wipe operation failed!")
        print()
        print("Error:")
        print(result.get("stderr", result.get("error", "Unknown error")))
        sys.exit(1)


if __name__ == "__main__":
    main()
