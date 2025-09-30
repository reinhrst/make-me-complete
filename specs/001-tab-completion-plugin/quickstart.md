# Quickstart Guide: ZSH Tab Completion Plugin

## Installation

### Prerequisites
- ZSH 5.8 or later
- Rust 1.75 or later (for building from source)
- Git for cloning the repository

### Option 1: Oh-My-ZSH Installation
```bash
# Clone the plugin
git clone https://github.com/user/zsh-tab-completer.git ~/.oh-my-zsh/custom/plugins/zsh-tab-completer

# Add to your .zshrc
plugins=(... zsh-tab-completer)

# Reload ZSH
source ~/.zshrc
```

### Option 2: Antigen Installation
```bash
# Add to your .zshrc
antigen bundle user/zsh-tab-completer

# Apply changes
antigen apply
```

### Option 3: Manual Installation
```bash
# Clone the repository
git clone https://github.com/user/zsh-tab-completer.git ~/.zsh/plugins/zsh-tab-completer

# Add to your .zshrc
source ~/.zsh/plugins/zsh-tab-completer/zsh-tab-completer.plugin.zsh

# Reload ZSH
source ~/.zshrc
```

## Basic Usage

### Tab Completion
Type any command and press Tab to see intelligent completions:

```bash
# File completion with case-insensitive matching
cd /doc<Tab>
# Shows: /documents/ /docs/

# Command completion
git ch<Tab>
# Shows: checkout cherry-pick

# Option completion
ls --<Tab>
# Shows: --all --long --human-readable
```

### Navigation
- **Tab**: Cycle forward through completions
- **Shift+Tab**: Cycle backward through completions
- **Any other key**: Accept current selection and execute the key

### Advanced Features

#### Quote Preservation
The plugin preserves your quote style when completing paths with spaces:

```bash
# Single quotes preserved
cd '/Application Da<Tab>
# Completes to: cd '/Application Data'

# Double quotes preserved
cd "/Application Da<Tab>
# Completes to: cd "/Application Data"
```

#### Undo Functionality
Press Shift+Tab immediately after an auto-completion to restore the original input:

```bash
cd /us<Tab>           # Auto-completes to: cd /users/
cd /users/<Shift+Tab> # Restores to: cd /us
```

#### Visual Feedback
- Completions are grouped by type (files, commands, options)
- Case-sensitive matches appear before case-insensitive ones
- Distinguishing letters are highlighted in bold
- Status message shows match count: "42 matches"

## Testing Your Installation

### Basic Functionality Test
```bash
# Test file completion
cd /tm<Tab>
# Should show /tmp/ if it exists

# Test command completion
mk<Tab>
# Should show mkdir, mktemp, etc.

# Test quote handling
cd '/Application<Tab>
# Should preserve single quotes in completion
```

### Performance Test
```bash
# Test in large directory
cd /usr/bin
ls <Tab>
# Should respond within 50ms with completions
```

### Integration Test
```bash
# Test with other completions
git checkout <Tab>
# Should show branch names mixed with files
```

## Troubleshooting

### Plugin Not Loading
1. Verify plugin is in the correct directory
2. Check that `fpath` includes the plugin directory:
   ```bash
   echo $fpath | grep zsh-tab-completer
   ```
3. Ensure `compinit` is called after adding to fpath

### Slow Performance
1. Check if you're in a directory with many files:
   ```bash
   ls | wc -l
   ```
2. Verify Rust binary is compiled in release mode
3. Check system resources with `top` or `htop`

### Completions Not Showing
1. Test basic ZSH completion:
   ```bash
   ls <Tab>
   ```
2. Check for conflicting completion functions:
   ```bash
   which _files
   ```
3. Reload completions:
   ```bash
   compinit
   ```

### Quote Issues
1. Test with different quote styles:
   ```bash
   cd "file with spaces<Tab>
   cd 'file with spaces<Tab>
   cd file\ with\ spaces<Tab>
   ```
2. Verify quote preservation in output

## Configuration

### Customizing Display Lines
Add to your `.zshrc` before loading the plugin:
```bash
export ZSH_COMPLETER_MAX_LINES=5  # Default: 3
```

### Color Customization
The plugin respects your `LS_COLORS` environment variable and ZSH's completion colors:
```bash
# Customize completion colors
zstyle ':completion:*' list-colors "${(s.:.)LS_COLORS}"
```

### Performance Tuning
```bash
# Adjust response timeout (default: 50ms)
export ZSH_COMPLETER_TIMEOUT=100

# Disable caching for testing
export ZSH_COMPLETER_NO_CACHE=1
```

## Advanced Usage

### Custom Completion Context
The plugin works with complex command structures:

```bash
# Multi-level completions
docker run -v $(pwd):<Tab>
# Completes container paths

# Environment variable expansion
echo $HOME/Doc<Tab>
# Completes to Documents folder
```

### Integration with Existing Tools
The plugin enhances rather than replaces existing completions:

```bash
# Git completions enhanced
git add src/<Tab>
# Shows modified files in src/ directory

# SSH hostname completion enhanced
ssh user@<Tab>
# Shows known hosts with intelligent matching
```

## Development and Contributing

### Building from Source
```bash
git clone https://github.com/user/zsh-tab-completer.git
cd zsh-tab-completer
cargo build --release
```

### Running Tests
```bash
# Unit tests
cargo test

# Integration tests
./tests/integration/test-completion.sh

# Container-based testing
container run --rm -v $(pwd):/workspace rust:1.75 cargo test
```

### Performance Benchmarking
```bash
# Measure completion response times
./scripts/benchmark-completion.sh

# Profile memory usage
cargo test --release -- --nocapture | grep "memory"
```

This quickstart guide covers all the essential functionality described in the specification, providing users with clear instructions for installation, usage, and troubleshooting while maintaining the focus on the key differentiating features of the plugin.