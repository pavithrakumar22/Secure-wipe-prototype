# CLEAN - Basic Delete

This is the basic wiping method that performs standard OS-level file deletion.

## Method Details

- **Operation**: Simple file/directory removal
- **Equivalent to**: OS "delete" command
- **Security Level**: Low
- **Speed**: Fastest
- **Recovery**: Files may be recoverable using data recovery tools

## How It Works

1. Traverses the target folder recursively
2. Deletes files using standard OS file removal
3. Removes empty directories
4. Generates deletion log

## Usage

```bash
# Run the wipe engine
./wipe_engine /path/to/folder

# On Windows
wipe_engine.exe C:\path\to\folder
```

## Output

- Console output showing deletion progress
- `wipe_result.json` - Detailed log of the operation

## When to Use

- Quick cleanup of non-sensitive data
- Testing the wiping system
- When speed is more important than security
- Data that doesn't require secure deletion

## Build Instructions

```bash
cargo build --release
```

The compiled binary will be in `target/release/wipe_engine` (or `wipe_engine.exe` on Windows).
