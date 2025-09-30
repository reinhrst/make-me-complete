#!/usr/bin/env zsh
# ZSH Tab Completer Plugin
# Intelligent tab completion with Rust core logic

# Plugin metadata
VERSION="0.1.0"
PLUGIN_NAME="zsh-tab-completer"

# Get plugin directory
ZSH_TAB_COMPLETER_DIR="${0:A:h}"

# Add completion functions to fpath
fpath=("${ZSH_TAB_COMPLETER_DIR}/completions" $fpath)

# Binary path detection
ZSH_TAB_COMPLETER_BIN=""
if [[ -x "${ZSH_TAB_COMPLETER_DIR}/../target/release/zsh-tab-completer" ]]; then
    # Development environment
    ZSH_TAB_COMPLETER_BIN="${ZSH_TAB_COMPLETER_DIR}/../target/release/zsh-tab-completer"
elif command -v zsh-tab-completer &> /dev/null; then
    # System installation
    ZSH_TAB_COMPLETER_BIN="zsh-tab-completer"
else
    echo "Warning: zsh-tab-completer binary not found" >&2
fi

# Configuration variables
export ZSH_COMPLETER_MAX_LINES=${ZSH_COMPLETER_MAX_LINES:-3}
export ZSH_COMPLETER_TIMEOUT=${ZSH_COMPLETER_TIMEOUT:-50}
export ZSH_COMPLETER_NO_CACHE=${ZSH_COMPLETER_NO_CACHE:-0}

# Load completion function
autoload -U _zsh_tab_completer

# Load key bindings
source "${ZSH_TAB_COMPLETER_DIR}/keybindings/tab-bindings.zsh"

# Initialize plugin
_zsh_tab_completer_init() {
    # Verify binary is available
    if [[ -z "$ZSH_TAB_COMPLETER_BIN" ]] || ! command -v "$ZSH_TAB_COMPLETER_BIN" &> /dev/null; then
        echo "Warning: zsh-tab-completer not available, falling back to default completion" >&2
        return 1
    fi

    # Test binary works
    if ! "$ZSH_TAB_COMPLETER_BIN" --version &> /dev/null; then
        echo "Warning: zsh-tab-completer binary not working properly" >&2
        return 1
    fi

    return 0
}

# Plugin initialization
if _zsh_tab_completer_init; then
    # Plugin loaded successfully
    true
fi