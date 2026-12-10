//! Shell completion script generation for `almanac`.

/// Generate a shell completion script for `bash`, `zsh`, `fish`, or `powershell`.
pub fn generate_completions(shell: &str) -> Result<String, String> {
    match shell {
        "bash" => Ok(BASH.to_string()),
        "zsh" => Ok(ZSH.to_string()),
        "fish" => Ok(FISH.to_string()),
        "powershell" | "pwsh" => Ok(POWERSHELL.to_string()),
        other => Err(format!(
            "unknown shell {other} (expected bash, zsh, fish, or powershell)"
        )),
    }
}

const BASH: &str = r#"_almanac() {
    local cur prev
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"

    local cmds="generate validate check migrate mcp mcp-config completions help"
    local flags="--site --url --domain --name --skill --openapi --agent-card --file --ci --fail-at --format --queries --token-env --fetch-remote --trust-keys --fetch-keys --fetch-attestations --command --version --help"

    if [[ ${COMP_CWORD} -eq 1 ]]; then
        COMPREPLY=( $(compgen -W "${cmds} --version -V --help -h" -- "${cur}") )
        return 0
    fi

    case "${prev}" in
        --fail-at)
            COMPREPLY=( $(compgen -W "critical major minor" -- "${cur}") )
            return 0
            ;;
        --format)
            COMPREPLY=( $(compgen -W "json text sarif github" -- "${cur}") )
            return 0
            ;;
        completions)
            COMPREPLY=( $(compgen -W "bash zsh fish powershell" -- "${cur}") )
            return 0
            ;;
        mcp-config)
            COMPREPLY=( $(compgen -W "claude-code codex cursor gemini" -- "${cur}") )
            return 0
            ;;
    esac

    if [[ "${cur}" == -* ]]; then
        COMPREPLY=( $(compgen -W "${flags}" -- "${cur}") )
        return 0
    fi
}

complete -F _almanac almanac
"#;

const ZSH: &str = r#"#compdef almanac

_almanac() {
  local -a commands
  commands=(
    'generate:Write the dual-path catalog and baseline from repo artifacts and live surface'
    'validate:Check a catalog beyond schema (URN anchoring, digests, path coherence, trust manifests)'
    'check:Compare published catalog, baseline, and live surface and exit nonzero on drift'
    'migrate:Verify a legacy ai-catalog.json against the live surface and emit the dual-path pair'
    'mcp:Start the read-only local stdio MCP server'
    'mcp-config:Print client MCP configuration for Claude Code, Codex, Cursor, or Gemini'
    'completions:Generate shell completion scripts'
    'help:Show command help'
  )

  _arguments -C \
    '(-V --version)'{-V,--version}'[Print version information]' \
    '(-h --help)'{-h,--help}'[Show help]' \
    '1:command:->cmds' \
    '*::arg:->args'

  case "$state" in
    cmds)
      _describe 'command' commands
      ;;
    args)
      case "$words[1]" in
        completions)
          _values 'shell' bash zsh fish powershell
          ;;
        mcp-config)
          _values 'client' claude-code codex cursor gemini
          ;;
        *)
          _arguments \
            '--site[Site directory]:directory:_files -/' \
            '--url[Live HTTP MCP endpoint]:url:' \
            '--domain[Publisher domain]:domain:' \
            '--name[Host display name override]:name:' \
            '--skill[Path to SKILL.md]:file:_files' \
            '*--openapi[Path to OpenAPI document]:file:_files' \
            '*--agent-card[Path to A2A agent card]:file:_files' \
            '--file[Single catalog file to validate]:file:_files' \
            '--ci[Path for migrate CI workflow output]:file:_files' \
            '--fail-at[Minimum severity that exits 1]:severity:(critical major minor)' \
            '--format[Output format]:format:(json text sarif github)' \
            '--queries[Comma-separated representative queries]:queries:' \
            '--token-env[Environment variable holding bearer token]:env:' \
            '--fetch-remote[Fetch remote artifacts during check]' \
            '--trust-keys[Path to JWKS or JWK verification keys]:file:_files' \
            '--fetch-keys[Resolve did:web keys over HTTPS]' \
            '--fetch-attestations[Fetch and verify attestation pins]' \
            '*--command[Stdio server command and arguments]:command:'
          ;;
      esac
      ;;
  esac
}

_almanac "$@"
"#;

const FISH: &str = r#"complete -c almanac -f
complete -c almanac -n "__fish_use_subcommand" -a "generate validate check migrate mcp mcp-config completions help"
complete -c almanac -n "__fish_use_subcommand" -s V -l version -d "Print version information"
complete -c almanac -n "__fish_use_subcommand" -s h -l help -d "Show help"
complete -c almanac -n "__fish_seen_subcommand_from completions" -a "bash zsh fish powershell"
complete -c almanac -n "__fish_seen_subcommand_from mcp-config" -a "claude-code codex cursor gemini"
complete -c almanac -l site -r -d "Site directory"
complete -c almanac -l url -r -d "Live HTTP MCP endpoint"
complete -c almanac -l domain -r -d "Publisher domain"
complete -c almanac -l name -r -d "Host display name override"
complete -c almanac -l skill -r -d "Path to SKILL.md"
complete -c almanac -l openapi -r -d "Path to OpenAPI document"
complete -c almanac -l agent-card -r -d "Path to A2A agent card"
complete -c almanac -l file -r -d "Catalog file to validate"
complete -c almanac -l ci -r -d "CI workflow path for migrate"
complete -c almanac -l fail-at -xa "critical major minor" -d "Fail severity"
complete -c almanac -l format -xa "json text sarif github" -d "Output format"
complete -c almanac -l queries -r -d "Comma-separated queries"
complete -c almanac -l token-env -r -d "Token environment variable"
complete -c almanac -l fetch-remote -d "Fetch remote artifacts"
complete -c almanac -l trust-keys -r -d "Path to JWKS or JWK file"
complete -c almanac -l fetch-keys -d "Resolve did:web keys over HTTPS"
complete -c almanac -l fetch-attestations -d "Fetch attestation pins"
complete -c almanac -l command -r -d "Stdio server command"
"#;

const POWERSHELL: &str = r#"Register-ArgumentCompleter -Native -CommandName almanac -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $commands = @('generate', 'validate', 'check', 'migrate', 'mcp', 'mcp-config', 'completions', 'help')
    $tokens = $commandAst.CommandElements
    if ($tokens.Count -le 2) {
        $commands | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
        }
        return
    }
    $sub = $tokens[1].Value
    if ($sub -eq 'completions') {
        @('bash', 'zsh', 'fish', 'powershell') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
        }
        return
    }
    if ($sub -eq 'mcp-config') {
        @('claude-code', 'codex', 'cursor', 'gemini') | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
            [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
        }
        return
    }
    $flags = @('--site', '--url', '--domain', '--name', '--skill', '--openapi', '--agent-card', '--file', '--ci', '--fail-at', '--format', '--queries', '--token-env', '--fetch-remote', '--trust-keys', '--fetch-keys', '--fetch-attestations', '--command', '--version', '--help')
    $flags | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_)
    }
}
"#;
