# Installation and Shell Completions

## Prebuilt release binaries (recommended)

POSIX (Linux `x86_64` / `aarch64`, macOS `aarch64` / `x86_64`), verified against `SHA256SUMS.txt`:

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/almanac-ai/v0.1.0/install.sh | sh
```

Windows PowerShell (`x86_64-pc-windows-msvc`), verified against `SHA256SUMS.txt`:

```powershell
irm https://raw.githubusercontent.com/david-engelmann/almanac-ai/v0.1.0/install.ps1 | iex
```

## Cargo, cargo-binstall, and Homebrew

```sh
cargo binstall almanac-cli
cargo install almanac-cli --locked
brew install --formula packaging/homebrew/almanac.rb
```

From a local clone:

```sh
git clone https://github.com/david-engelmann/almanac-ai.git
cd almanac-ai
cargo install --path crates/almanac-cli --locked
almanac --version
```

## Shell completions

Generate completion scripts for `bash`, `zsh`, `fish`, or `powershell`:

```sh
almanac completions zsh > ~/.zfunc/_almanac
almanac completions bash > ~/.local/share/bash-completion/completions/almanac
almanac completions fish > ~/.config/fish/completions/almanac.fish
```
