# MECCHA CHAMELEON EOS Fix

A small Windows utility that applies the workaround for the MECCHA CHAMELEON login issue where Epic Online Services (EOS) rejects the session with the message `invalid or missing authentication token`.

This project writes a minimal configuration patch to the game's local Unreal Engine config file so the game authenticates anonymously instead of trying to reuse a broken Steam-derived token flow.

## What the tool does

The program creates or updates this file:

```text
%LOCALAPPDATA%\Chameleon\Saved\Config\Windows\Engine.ini
```

If the file already exists, it is preserved by creating a backup named:

```text
%LOCALAPPDATA%\Chameleon\Saved\Config\Windows\Engine.ini.bak
```

The utility then writes:

```ini
[EpicOnlineServices]
AuthenticationGraph=Anonymous
```

This forces the game to use the anonymous EOS authentication graph, which avoids the failure mode caused by invalid or missing credentials during the Steam-to-EOS sign-in flow.

## Why this is needed

MECCHA CHAMELEON appears to rely on Epic Online Services during startup and login. Some installations end up with a configuration state in which the game attempts to authenticate with an invalid or missing token. The result is a fatal login failure even though the game itself is installed and launched correctly.

This workaround is intentionally narrow and safe:

- It only touches the local Unreal Engine config used by the game.
- It preserves a backup before replacing or creating the config.
- It can be reverted with the `--remove` flag.
- It does not modify the game executable, Steam data, or the rest of the system.

## How to use it

### Apply the fix

Run the compiled executable from the game install or from a folder that can access the local app data path:

```powershell
meccha-eos-fix.exe
```

This will create the required config and tell you where it was written.

### Remove the fix

If you want to revert the change:

```powershell
meccha-eos-fix.exe --remove
```

This will restore the backup if one exists, or delete the injected config section if the file was created by this tool.

### Command-line behavior

- Default mode: apply the fix
- `--remove` / `-r`: remove and restore the previous config

## Build details

The project is a Rust binary compiled for Windows. The repository includes a release build in the `releases` directory for convenience.

To rebuild manually:

```powershell
cargo build --release
```

The output binary is typically located at:

```text
target\release\meccha-eos-fix.exe
```

## Safety and notes

- The tool only touches the game's local config under `%LOCALAPPDATA%`.
- If the game has already been patched, the tool detects that and exits without rewriting anything.
- If a backup already exists, it does not overwrite it automatically.
- The fix should be used alongside Steam launching as expected by the game, since the purpose is to repair the EOS auth issue rather than replace the game launcher.

## Typical user flow

1. Launch the project from Steam.
2. If the game fails with the EOS token issue, run `meccha-eos-fix.exe`.
3. Restart the game.
4. If you want to undo the patch later, run `meccha-eos-fix.exe --remove`.

## License

This project is distributed as a local utility for the MECCHA CHAMELEON community fix workflow. Use it carefully and only on systems where you are authorized to modify the game's local configuration.
