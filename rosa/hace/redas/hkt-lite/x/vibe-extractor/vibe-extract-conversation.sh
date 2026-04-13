#!/bin/bash

# Vibe Conversation Extractor for HKT-lite RDA
# Extracts conversation content from HTML files and converts to AIL format
# Usage: ./vibe-extract-conversation.sh <input_html> [output_dir]

set -euo pipefail

# Color codes for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Logging function
log() {
    echo -e "${BLUE}[VIBE]${NC} $1"
}

error() {
    echo -e "${RED}[ERROR]${NC} $1" >&2
}

success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

# Function to extract conversation content from HTML
extract_conversation() {
    local input_file="$1"
    local output_dir="$2"
    
    log "Extracting conversation from: $input_file"
    
    # Create output directory if it doesn't exist
    mkdir -p "$output_dir"
    
    # Extract title and basic info
    local title=$(grep -oP '<title>\K[^<]+' "$input_file" 2>/dev/null || echo "Untitled Conversation")
    local timestamp=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
    local file_hash=$(sha256sum "$input_file" | cut -d' ' -f1 | cut -c1-8)
    
    # Generate output filename
    local safe_title=$(echo "$title" | sed 's/[^a-zA-Z0-9]/_/g' | tr '[:upper:]' '[:lower:]' | cut -c1-30)
    local output_file="$output_dir/${safe_title}-${file_hash}.ail"
    
    log "Processing conversation: $title"
    
    # Start AIL header
    cat > "$output_file" << EOF
---
header:
  id: SMF://hkt-lite.conversation.extracted.v1
  intent: EXTRACT_CONVERSATION
  status: PROCESSED
  locale: vi-85
  version: "1.0.0"
  authority: VIBE_EXTRACTOR
  created: "$timestamp"
  source_file: "$(basename "$input_file")"
  source_hash: "$file_hash"
  extractor_version: "1.0.0"
  tags: [conversation, extracted, hkt-lite, vibe]
---

# Conversation: $title
## Extracted from ChatGPT/HTML source

EOF
    
    # Extract conversation messages
    log "Extracting messages..."
    
    # Try to extract from common HTML conversation structures
    local extracted_content=""
    
    # Method 1: Look for ChatGPT-style conversation blocks
    if grep -q 'class=".*message.*"' "$input_file"; then
        extracted_content=$(grep -oP '(?<=class="[^"]*message[^"]*">)[^<]*(?=</)' "$input_file" | sed 's/^/- /' | head -50)
    
    # Method 2: Look for pre/code blocks that might contain conversation
    elif grep -q '<pre[^>]*>' "$input_file"; then
        extracted_content=$(grep -oP '(?<=<pre[^>]*>)[\s\S]*?(?=</pre>)' "$input_file" | sed 's/^/    /' | head -50)
    
    # Method 3: Extract all text content and clean it
    else
        extracted_content=$(lynx -dump -nolist "$input_file" 2>/dev/null | grep -v '^$' | head -50 | sed 's/^/- /')
    fi
    
    if [[ -n "$extracted_content" ]]; then
        echo "## Extracted Content" >> "$output_file"
        echo "" >> "$output_file"
        echo "$extracted_content" >> "$output_file"
    else
        warning "No conversation content found, extracting raw text"
        echo "## Raw Text Content" >> "$output_file"
        echo "" >> "$output_file"
        lynx -dump -nolist "$input_file" 2>/dev/null | head -100 | sed 's/^/    /' >> "$output_file"
    fi
    
    # Add metadata section
    cat >> "$output_file" << EOF

---

## Metadata

### Extraction Info
- **Source File**: $(basename "$input_file")
- **Extraction Time**: $timestamp
- **File Hash**: $file_hash
- **Extraction Method**: HTML parsing + text extraction

### Content Statistics
- **Lines Processed**: $(wc -l < "$input_file")
- **Estimated Messages**: $(echo "$extracted_content" | grep -c '^-' || echo "0")
- **File Size**: $(du -h "$input_file" | cut -f1)

### HKT-lite Integration
- **Target Space**: HA (Hace Device)
- **Storage Format**: AIL (Alliance Intent Language)
- **Intended Use**: Knowledge extraction and canon processing
- **RDA Compatibility**: HKT-lite v1.0+

EOF
    
    success "Conversation extracted to: $output_file"
    
    # Generate additional processing files
    generate_processing_files "$output_file" "$output_dir"
    
    echo "$output_file"
}

# Generate additional processing files for HKT-lite workflow
generate_processing_files() {
    local main_file="$1"
    local output_dir="$2"
    local base_name=$(basename "$main_file" .ail)
    
    log "Generating processing files for HKT-lite workflow"
    
    # Create draft version for editing
    cp "$main_file" "$output_dir/${base_name}-draft.ail"
    
    # Create protocol file for processing steps
    cat > "$output_dir/${base_name}-protocol.ail" << EOF
---
header:
  id: SMF://hkt-lite.conversation.protocol.v1
  intent: PROCESSING_PROTOCOL
  status: DRAFT
  locale: vi-85
  version: "1.0.0"
  authority: HKT_LITE_PROCESSOR
  source_ref: "$(basename "$main_file")"
  tags: [protocol, processing, hkt-lite, conversation]
---

# Processing Protocol for Conversation: $(basename "$main_file" .ail)

## Phase 1: Initial Extraction
- [ ] Extract conversation content from HTML
- [ ] Generate AIL format with metadata
- [ ] Validate content structure

## Phase 2: Content Refinement
- [ ] Review extracted messages for accuracy
- [ ] Clean formatting and structure
- [ ] Identify key topics and entities

## Phase 3: Canon Integration
- [ ] Convert to HKT-lite storage format
- [ ] Generate AFC (Artifact Content) references
- [ ] Index for search and retrieval

## Phase 4: Knowledge Processing
- [ ] Extract actionable insights
- [ ] Tag with relevant domains
- [ ] Link to existing knowledge base

## Phase 5: Final Validation
- [ ] Verify AIL compliance
- [ ] Test integration with HKT-lite
- [ ] Archive source and processed files

EOF
    
    # Create insight template
    cat > "$output_dir/${base_name}-insight.ail" << EOF
---
header:
  id: SMF://hkt-lite.conversation.insight.v1
  intent: KNOWLEDGE_INSIGHT
  status: PENDING
  locale: vi-85
  version: "1.0.0"
  authority: HKT_LITE_ANALYZER
  source_ref: "$(basename "$main_file")"
  tags: [insight, analysis, knowledge, hkt-lite]
---

# Knowledge Insights for Conversation: $(basename "$main_file" .ail)

## Key Topics Identified
- [Topic 1]: Brief description
- [Topic 2]: Brief description
- [Topic 3]: Brief description

## Technical Insights
- **Architecture**: Key architectural decisions or patterns
- **Implementation**: Technical implementation details
- **Integration**: Integration points and considerations

## Actionable Items
1. [Action 1]: Description and priority
2. [Action 2]: Description and priority
3. [Action 3]: Description and priority

## Related Resources
- Resource 1: Description and link
- Resource 2: Description and link
- Resource 3: Description and link

## Recommendations
- Recommendation 1: Detailed recommendation
- Recommendation 2: Detailed recommendation

EOF
    
    success "Processing files generated in: $output_dir"
}

# Main function
main() {
    if [[ $# -lt 1 ]]; then
        error "Usage: $0 <input_html_file> [output_directory]"
        error "Example: $0 conversation.html ./extracted"
        exit 1
    fi
    
    local input_file="$1"
    local output_dir="${2:-./extracted}"
    
    # Validate input file
    if [[ ! -f "$input_file" ]]; then
        error "Input file not found: $input_file"
        exit 1
    fi
    
    # Check if file is HTML
    if ! file "$input_file" | grep -q "HTML"; then
        warning "File may not be HTML, attempting extraction anyway"
    fi
    
    log "Starting Vibe Conversation Extraction"
    log "Input: $input_file"
    log "Output Directory: $output_dir"
    
    # Create actor-specific output directory structure
    local actor_output="$output_dir/x/vibe-extractor/$(date +%Y%m%d)"
    mkdir -p "$actor_output"
    
    # Extract conversation
    local result_file=$(extract_conversation "$input_file" "$actor_output")
    
    success "Extraction completed successfully!"
    log "Results saved to: $actor_output"
    log "Main file: $(basename "$result_file")"
    
    # Show summary
    echo
    log "=== Extraction Summary ==="
    log "Source: $input_file"
    log "Output: $actor_output"
    log "Files created:"
    ls -la "$actor_output"/*.ail 2>/dev/null | while read line; do
        echo "  - $(basename "$line")"
    done
}

# Run main function with all arguments
main "$@"