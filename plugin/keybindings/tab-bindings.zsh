#!/usr/bin/env zsh
# Key bindings for ZSH tab completer

# Create widget functions
zle -N _zsh_tab_completer_complete
zle -N _zsh_tab_completer_undo

# Bind Tab to our completion function
bindkey '^I' _zsh_tab_completer_complete

# Bind Shift+Tab to our undo function
bindkey '^[[Z' _zsh_tab_completer_undo

# Alternative Shift+Tab binding for different terminals
bindkey '^[Z' _zsh_tab_completer_undo