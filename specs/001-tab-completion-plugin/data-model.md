# Data Model: ZSH Tab Completion Plugin

## Core Entities

### CompletionItem
Represents a single completion candidate with metadata for display and selection.

**Fields**:
- `text: String` - The completion text to be inserted
- `description: Option<String>` - Optional description for display
- `match_type: MatchType` - Whether match is case-sensitive or case-insensitive
- `item_type: ItemType` - Category (file, directory, command, option)
- `display_text: String` - Formatted text for visual display with highlighting

**Validation Rules**:
- `text` must not be empty
- `text` must not contain newline characters
- `description` if present must be single line
- `display_text` must be valid terminal escape sequences

### CompletionGroup
Collection of completion items organized under a common header for display.

**Fields**:
- `header: String` - Group display name (e.g., "Files", "Commands")
- `items: Vec<CompletionItem>` - Completion items in this group
- `max_display_lines: usize` - Maximum lines to show (default: 3)
- `sort_order: u8` - Priority for group display ordering

**Validation Rules**:
- `header` must not be empty
- `items` must contain at least one item
- `max_display_lines` must be between 1 and 10
- Items within group must be sorted by match type (case-sensitive first)

### SelectionState
Manages the current position and navigation state in the completion interface.

**Fields**:
- `mode: SelectionMode` - Current selection mode (null, item, prefix_removed)
- `selected_index: Option<usize>` - Index of currently selected item
- `group_index: usize` - Which group contains the selected item
- `visible_range: (usize, usize)` - Range of visible items for horizontal scrolling
- `original_input: String` - Original command line for undo functionality

**State Transitions**:
- `Null -> Item`: Tab pressed from null state
- `Item -> Item`: Tab/Shift+Tab navigation
- `Item -> Null`: Shift+Tab at first position
- `Item -> PrefixRemoved`: Tab at last position or Shift+Tab from null
- `PrefixRemoved -> Null`: Tab pressed
- `Any -> Closed`: Non-tab key pressed

**Validation Rules**:
- `selected_index` when Some must be valid index in current group
- `group_index` must be valid index in groups array
- `visible_range` must be within bounds of total items
- State transitions must follow defined rules

### QuoteContext
Manages quote style preservation and escaping for paths with special characters.

**Fields**:
- `quote_style: QuoteStyle` - Current quoting (None, Single, Double, Backslash)
- `needs_escaping: bool` - Whether current token requires escaping
- `escape_chars: Vec<char>` - Characters that need escaping in current context

**Quote Style Rules**:
- `Single`: Preserve single quotes, escape embedded single quotes
- `Double`: Preserve double quotes, escape embedded double quotes and variables
- `Backslash`: Use backslash escaping for special characters
- `None`: Detect mixed style or apply appropriate escaping

**Validation Rules**:
- Quote style must be consistently applied within a token
- Escape characters must be valid for the selected quote style
- Mixed quote styles default to backslash escaping

### CompletionRequest
Input data for completion engine processing.

**Fields**:
- `line: String` - Full command line text
- `cursor_position: usize` - Current cursor position in line
- `context: CompletionContext` - Parsing context (command, argument, option)
- `working_directory: PathBuf` - Current working directory
- `environment: HashMap<String, String>` - Relevant environment variables

**Validation Rules**:
- `cursor_position` must be <= line.len()
- `working_directory` must exist and be accessible
- `line` must be valid UTF-8

### CompletionResponse
Output data from completion engine with all completion information.

**Fields**:
- `groups: Vec<CompletionGroup>` - Grouped completion items
- `common_prefix: Option<String>` - Shared prefix for all completions
- `status_message: Option<String>` - Status or error message
- `total_matches: usize` - Total number of completion items
- `response_time_ms: u64` - Processing time for performance monitoring

**Validation Rules**:
- If `groups` is empty, `status_message` should explain why
- `total_matches` must equal sum of items across all groups
- `common_prefix` if present must be prefix of all completion items
- `response_time_ms` should be < 50ms for interactive performance

## Relationships

### Composition
- `CompletionResponse` contains multiple `CompletionGroup`
- `CompletionGroup` contains multiple `CompletionItem`
- `SelectionState` references items within `CompletionGroup`

### Dependencies
- `CompletionItem` depends on `QuoteContext` for proper text formatting
- `SelectionState` depends on `CompletionResponse` structure for navigation
- `CompletionRequest` provides context for generating `CompletionResponse`

## State Management

### Session State
The completion engine maintains session state between keystrokes:
- Current `SelectionState` for navigation
- Cached `CompletionResponse` for performance
- Last `CompletionRequest` for incremental updates

### Performance Considerations
- Cache expensive file system operations
- Incrementally update completions when input changes minimally
- Lazy load completion items for large directories
- Maintain maximum response time of 50ms

## Data Flow

1. **Input Processing**: `CompletionRequest` → Parse command line and cursor position
2. **Completion Generation**: Generate `CompletionResponse` with grouped items
3. **State Management**: Update `SelectionState` based on user navigation
4. **Output Formatting**: Format items with `QuoteContext` for shell consumption
5. **Caching**: Store results for performance optimization

This data model provides a solid foundation for implementing the complex completion logic while maintaining clear separation of concerns and enabling comprehensive testing.