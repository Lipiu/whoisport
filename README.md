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

To avoid typing that every time, add an alias to your `~/.bashrc` or `~/.zshrc`:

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