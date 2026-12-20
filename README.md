# whoisport

A tiny command-line tool that tells you **which process is using a port**.

```console
$ whoisport 5432
PID: 932     Process name: postgres
```

## Installation

You need [Rust](https://rustup.rs) installed.

```bash
git clone https://github.com/Lipiu/whoisport.git
cd whoisport
cargo install --path .
```

Or install straight from GitHub, without cloning:

```bash
cargo install --git https://github.com/Lipiu/whoisport.git
```

The binary is installed to `~/.cargo/bin/whoisport`.

## Usage

```bash
whoisport <port>
```

| Example          | Result                                    |
| ---------------- | ----------------------------------------- |
| `whoisport 8080` | Shows the process listening on port 8080  |
| `whoisport 5432` | Shows the process listening on port 5432  |

If nothing is using the port, you'll get an error saying no listener was found.

## Seeing processes owned by other users

On Linux, you can only see which process owns a port if you own that process or run as root. For services like Postgres or `systemd-resolved`, run the tool with `sudo`:

```bash
sudo ~/.cargo/bin/whoisport 5432
```

To avoid typing that every time, add an alias to your `~/.bashrc`, `~/.zshrc` or `fish`:
## Setting up the `whoisport` command

On Linux, seeing which process owns a port usually requires root, so the easiest setup is an alias that runs the tool with `sudo`. Pick the steps for your shell (run `echo $SHELL` if you're not sure which one you use).

### Bash

1. Add the alias to `~/.bashrc`:
   ```bash
   echo "alias whoisport='sudo ~/.cargo/bin/whoisport'" >> ~/.bashrc
   ```
2. Reload the config (or open a new terminal):
   ```bash
   source ~/.bashrc
   ```

### Zsh

1. Add the alias to `~/.zshrc`:
   ```zsh
   echo "alias whoisport='sudo ~/.cargo/bin/whoisport'" >> ~/.zshrc
   ```
2. Reload the config (or open a new terminal):
   ```zsh
   source ~/.zshrc
   ```

### Fish

1. Save the alias (this is persistent, no config file editing needed):
   ```fish
   alias --save whoisport 'sudo ~/.cargo/bin/whoisport'
   ```
2. That's it. Fish loads it automatically in every new terminal.

### Verify

Open a new terminal and run:

```bash
type whoisport
```

It should report that `whoisport` is an alias (bash/zsh) or a function (fish). Then try:

```bash
whoisport 5432
```

```bash
alias whoisport='sudo ~/.cargo/bin/whoisport'
```

## Updating

Pull the latest changes and reinstall:

```bash
git pull
cargo install --path . --force
```

## Notes

- Only TCP ports are checked for now.
- This tool is read-only. It never kills or modifies processes.
- Built with the [`listeners`](https://crates.io/crates/listeners) crate.