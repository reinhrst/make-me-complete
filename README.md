# ZSH Tab Completer

Intelligent tab completion plugin for ZSH with Rust core logic, providing advanced completion features with visual feedback and seamless integration.

## Features

- **Case-insensitive completion** with case-sensitive prioritization
- **Quote preservation** for paths with special characters
- **Visual feedback** with grouped completions and status messages
- **Advanced navigation** with Tab/Shift+Tab cycling
- **Undo functionality** for completion actions
- **High performance** with <50ms response times
- **Plugin manager support** for oh-my-zsh, antigen, and nix

## Installation

### Prerequisites

- ZSH 5.8 or later
- Rust 1.75+ (for building from source)

### Oh-My-ZSH

```bash
git clone https://github.com/user/zsh-tab-completer.git ~/.oh-my-zsh/custom/plugins/zsh-tab-completer
```

Add to your `.zshrc`:
```bash
plugins=(... zsh-tab-completer)
```

### Antigen

```bash
antigen bundle user/zsh-tab-completer
```

### Manual Installation

```bash
git clone https://github.com/user/zsh-tab-completer.git ~/.zsh/plugins/zsh-tab-completer
echo 'source ~/.zsh/plugins/zsh-tab-completer/zsh-tab-completer.plugin.zsh' >> ~/.zshrc
```

## Usage

Simply use Tab completion as normal. The plugin enhances default ZSH completion with:

- **Smart matching**: Type `/doc<Tab>` to see both `/documents/` and `/docs/`
- **Quote handling**: `'/Application Da<Tab>` preserves single quotes
- **Navigation**: Use Tab/Shift+Tab to cycle through options
- **Undo**: Shift+Tab immediately after completion restores original

## Development

### Building

```bash
cargo build --release
```

### Testing

```bash
# Run Rust tests
cargo test

# Test in container
./scripts/dev-container.sh test

# Manual testing
zsh -c "source plugin/zsh-tab-completer.plugin.zsh"
```

### Container Development

```bash
# Build development container
./scripts/dev-container.sh build

# Start development environment
./scripts/dev-container.sh dev
```

## Configuration

```bash
# Maximum lines per completion group (default: 3)
export ZSH_COMPLETER_MAX_LINES=5

# Response timeout in milliseconds (default: 50)
export ZSH_COMPLETER_TIMEOUT=100

# Disable caching for testing (default: 0)
export ZSH_COMPLETER_NO_CACHE=1
```

## License

MIT License - see LICENSE file for details.