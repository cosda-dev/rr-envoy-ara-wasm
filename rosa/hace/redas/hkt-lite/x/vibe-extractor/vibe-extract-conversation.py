#!/usr/bin/env python3
"""
Vibe Conversation Extractor for HKT-lite RDA (Python Version)
Extracts conversation content from HTML files and converts to AIL format
Usage: python vibe-extract-conversation.py <input_html> [output_dir]
"""

import os
import sys
import re
import hashlib
import argparse
from datetime import datetime
from pathlib import Path
from typing import List, Dict, Optional

try:
    from bs4 import BeautifulSoup
    BS4_AVAILABLE = True
except ImportError:
    BS4_AVAILABLE = False

# Color codes for output
class Colors:
    BLUE = '\033[94m'
    GREEN = '\033[92m'
    YELLOW = '\033[93m'
    RED = '\033[91m'
    ENDC = '\033[0m'

def log(message: str) -> None:
    """Log a message with blue color."""
    print(f"{Colors.BLUE}[VIBE]{Colors.ENDC} {message}")

def success(message: str) -> None:
    """Log a success message with green color."""
    print(f"{Colors.GREEN}[SUCCESS]{Colors.ENDC} {message}")

def warning(message: str) -> None:
    """Log a warning message with yellow color."""
    print(f"{Colors.YELLOW}[WARNING]{Colors.ENDC} {message}")

def error(message: str) -> None:
    """Log an error message with red color."""
    print(f"{Colors.RED}[ERROR]{Colors.ENDC} {message}", file=sys.stderr)

def get_file_hash(file_path: str, length: int = 8) -> str:
    """Get SHA256 hash of a file."""
    try:
        with open(file_path, 'rb') as f:
            return hashlib.sha256(f.read()).hexdigest()[:length]
    except Exception as e:
        error(f"Could not hash file: {e}")
        return "unknown"

def safe_filename(title: str, max_length: int = 30) -> str:
    """Convert title to safe filename."""
    safe = re.sub(r'[^a-zA-Z0-9]', '_', title)
    safe = safe.lower()
    return safe[:max_length] if len(safe) > max_length else safe

class ConversationExtractor:
    """Main conversation extractor class."""
    
    def __init__(self):
        self.hkt_lite_space = "HA"
        self.hkt_lite_actor = "vibe-extractor"
        self.hkt_lite_version = "1.0.0"
        self.ail_version = "v1.0"
        
    def extract_title(self, html_content: str) -> str:
        """Extract title from HTML content."""
        if BS4_AVAILABLE:
            soup = BeautifulSoup(html_content, 'html.parser')
            title_tag = soup.find('title')
            if title_tag and title_tag.string:
                return title_tag.string.strip()
        
        # Fallback regex method
        title_match = re.search(r'<title>([^<]+)</title>', html_content, re.IGNORECASE)
        if title_match:
            return title_match.group(1).strip()
        
        return "Untitled Conversation"
    
    def extract_conversation_bs4(self, html_content: str) -> List[str]:
        """Extract conversation using BeautifulSoup."""
        if not BS4_AVAILABLE:
            return []
        
        soup = BeautifulSoup(html_content, 'html.parser')
        messages = []
        
        # Look for common conversation patterns
        conversation_divs = soup.find_all(['div', 'section'], class_=re.compile(r'.*message.*', re.I))
        if conversation_divs:
            for div in conversation_divs:
                text = div.get_text(strip=True)
                if text and len(text) > 10:  # Filter out very short text
                    messages.append(text)
        
        # Look for specific message classes
        message_elements = soup.find_all(class_=re.compile(r'.*message.*', re.I))
        if message_elements:
            for elem in message_elements:
                text = elem.get_text(strip=True)
                if text and len(text) > 10:
                    messages.append(text)
        
        return messages
    
    def extract_conversation_regex(self, html_content: str) -> List[str]:
        """Extract conversation using regex patterns."""
        messages = []
        
        # Look for message content in divs/spans
        patterns = [
            r'<div[^>]*class="[^"]*message[^"]*"[^>]*>(.*?)</div>',
            r'<span[^>]*class="[^"]*message[^"]*"[^>]*>(.*?)</span>',
            r'<p[^>]*class="[^"]*message[^"]*"[^>]*>(.*?)</p>',
            r'<div[^>]*>([^<]+)</div>',  # Simple div content
        ]
        
        for pattern in patterns:
            matches = re.findall(pattern, html_content, re.DOTALL | re.IGNORECASE)
            for match in matches:
                # Clean up HTML tags
                clean_text = re.sub(r'<[^>]+>', '', match).strip()
                if clean_text and len(clean_text) > 10:
                    messages.append(clean_text)
        
        return messages
    
    def extract_raw_text(self, html_content: str) -> List[str]:
        """Extract raw text from HTML."""
        # Remove script and style tags
        clean_html = re.sub(r'<(script|style)[^>]*>.*?</\1>', '', html_content, flags=re.DOTALL | re.IGNORECASE)
        
        # Remove HTML tags
        text_content = re.sub(r'<[^>]+>', '', clean_html)
        
        # Split into lines and clean
        lines = []
        for line in text_content.split('\n'):
            line = line.strip()
            if line and len(line) > 10:  # Filter out very short lines
                lines.append(line)
        
        return lines
    
    def extract_conversation(self, html_content: str) -> Dict[str, List[str]]:
        """Extract conversation from HTML content."""
        log("Extracting messages...")
        
        # Try different extraction methods
        messages = []
        method = "unknown"
        
        # Method 1: BeautifulSoup extraction
        if BS4_AVAILABLE:
            messages = self.extract_conversation_bs4(html_content)
            if messages:
                method = "beautifulsoup"
        
        # Method 2: Regex extraction
        if not messages:
            messages = self.extract_conversation_regex(html_content)
            if messages:
                method = "regex"
        
        # Method 3: Raw text extraction
        if not messages:
            messages = self.extract_raw_text(html_content)
            if messages:
                method = "raw_text"
                warning("No conversation content found, extracting raw text")
        
        return {
            "messages": messages,
            "method": method,
            "count": len(messages)
        }
    
    def generate_ail_header(self, title: str, source_file: str, file_hash: str, timestamp: str) -> str:
        """Generate AIL format header."""
        return f"""---
header:
  id: SMF://hkt-lite.conversation.extracted.v1
  intent: EXTRACT_CONVERSATION
  status: PROCESSED
  locale: vi-85
  version: "1.0.0"
  authority: VIBE_EXTRACTOR
  created: "{timestamp}"
  source_file: "{source_file}"
  source_hash: "{file_hash}"
  extractor_version: "1.0.0"
  tags: [conversation, extracted, hkt-lite, vibe]
---

# Conversation: {title}
## Extracted from ChatGPT/HTML source

"""
    
    def generate_content_section(self, messages: List[str], method: str) -> str:
        """Generate content section."""
        if not messages:
            return "## No Content Extracted\n\nNo conversation content could be extracted from the source file.\n"
        
        content = "## Extracted Content\n\n"
        
        if method == "raw_text":
            content = "## Raw Text Content\n\n"
            for message in messages[:50]:  # Limit to 50 messages
                content += f"    {message}\n"
        else:
            for message in messages[:50]:  # Limit to 50 messages
                content += f"- {message}\n"
        
        return content
    
    def generate_metadata_section(self, source_file: str, timestamp: str, file_hash: str, 
                                 method: str, message_count: int, file_size: int, lines_processed: int) -> str:
        """Generate metadata section."""
        return f"""
---

## Metadata

### Extraction Info
- **Source File**: {source_file}
- **Extraction Time**: {timestamp}
- **File Hash**: {file_hash}
- **Extraction Method**: {method}

### Content Statistics
- **Lines Processed**: {lines_processed}
- **Estimated Messages**: {message_count}
- **File Size**: "{file_size / 1024:.2f} KB"

### HKT-lite Integration
- **Target Space**: {self.hkt_lite_space} (Hace Device)
- **Storage Format**: AIL (Alliance Intent Language)
- **Intended Use**: Knowledge extraction and canon processing
- **RDA Compatibility**: HKT-lite v{self.hkt_lite_version}

"""
    
    def generate_processing_files(self, main_file: str, output_dir: str, base_name: str) -> None:
        """Generate additional processing files for HKT-lite workflow."""
        log("Generating processing files for HKT-lite workflow")
        
        # Create draft version
        draft_file = os.path.join(output_dir, f"{base_name}-draft.ail")
        with open(main_file, 'r', encoding='utf-8') as f:
            content = f.read()
        with open(draft_file, 'w', encoding='utf-8') as f:
            f.write(content)
        
        # Create protocol file
        protocol_file = os.path.join(output_dir, f"{base_name}-protocol.ail")
        protocol_content = f"""---
header:
  id: SMF://hkt-lite.conversation.protocol.v1
  intent: PROCESSING_PROTOCOL
  status: DRAFT
  locale: vi-85
  version: "1.0.0"
  authority: HKT_LITE_PROCESSOR
  source_ref: "{os.path.basename(main_file)}"
  tags: [protocol, processing, hkt-lite, conversation]
---

# Processing Protocol for Conversation: {base_name}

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

"""
        with open(protocol_file, 'w', encoding='utf-8') as f:
            f.write(protocol_content)
        
        # Create insight template
        insight_file = os.path.join(output_dir, f"{base_name}-insight.ail")
        insight_content = f"""---
header:
  id: SMF://hkt-lite.conversation.insight.v1
  intent: KNOWLEDGE_INSIGHT
  status: PENDING
  locale: vi-85
  version: "1.0.0"
  authority: HKT_LITE_ANALYZER
  source_ref: "{os.path.basename(main_file)}"
  tags: [insight, analysis, knowledge, hkt-lite]
---

# Knowledge Insights for Conversation: {base_name}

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

"""
        with open(insight_file, 'w', encoding='utf-8') as f:
            f.write(insight_content)
        
        success("Processing files generated")
    
    def process_file(self, input_file: str, output_dir: str) -> str:
        """Process a single HTML file."""
        log(f"Processing file: {input_file}")
        
        # Read input file
        try:
            with open(input_file, 'r', encoding='utf-8') as f:
                html_content = f.read()
        except Exception as e:
            error(f"Could not read input file: {e}")
            return ""
        
        # Extract basic info
        title = self.extract_title(html_content)
        timestamp = datetime.utcnow().strftime("%Y-%m-%dT%H:%M:%SZ")
        file_hash = get_file_hash(input_file)
        source_filename = os.path.basename(input_file)
        
        log(f"Extracting conversation: {title}")
        
        # Extract conversation
        extraction_result = self.extract_conversation(html_content)
        
        # Generate output filename
        safe_title = safe_filename(title)
        output_filename = f"{safe_title}-{file_hash}.ail"
        output_path = os.path.join(output_dir, output_filename)
        
        # Generate AIL content
        ail_content = self.generate_ail_header(title, source_filename, file_hash, timestamp)
        ail_content += self.generate_content_section(extraction_result["messages"], extraction_result["method"])
        
        # Add metadata
        file_size = os.path.getsize(input_file)
        lines_processed = len(html_content.split('\n'))
        ail_content += self.generate_metadata_section(
            source_filename, timestamp, file_hash, 
            extraction_result["method"], extraction_result["count"], 
            file_size, lines_processed
        )
        
        # Write output file
        try:
            with open(output_path, 'w', encoding='utf-8') as f:
                f.write(ail_content)
            success(f"Conversation extracted to: {output_path}")
        except Exception as e:
            error(f"Could not write output file: {e}")
            return ""
        
        # Generate additional processing files
        base_name = os.path.splitext(output_filename)[0]
        self.generate_processing_files(output_path, output_dir, base_name)
        
        return output_path

def main():
    """Main function."""
    parser = argparse.ArgumentParser(description="Vibe Conversation Extractor for HKT-lite RDA")
    parser.add_argument("input_file", help="Input HTML file")
    parser.add_argument("output_dir", nargs="?", default="./extracted", help="Output directory")
    parser.add_argument("--actor-path", default="x/vibe-extractor", help="Actor-specific output path")
    parser.add_argument("--no-color", action="store_true", help="Disable colored output")
    
    args = parser.parse_args()
    
    # Disable colors if requested
    if args.no_color:
        Colors.BLUE = Colors.GREEN = Colors.YELLOW = Colors.RED = Colors.ENDC = ""
    
    # Validate input file
    if not os.path.exists(args.input_file):
        error(f"Input file not found: {args.input_file}")
        sys.exit(1)
    
    # Create extractor
    extractor = ConversationExtractor()
    
    log("Starting Vibe Conversation Extraction")
    log(f"Input: {args.input_file}")
    log(f"Output Directory: {args.output_dir}")
    
    # Create actor-specific output directory structure
    actor_output = os.path.join(args.output_dir, args.actor_path, datetime.now().strftime("%Y%m%d"))
    os.makedirs(actor_output, exist_ok=True)
    
    # Process file
    result_file = extractor.process_file(args.input_file, actor_output)
    
    if result_file:
        success("Extraction completed successfully!")
        log(f"Results saved to: {actor_output}")
        log(f"Main file: {os.path.basename(result_file)}")
        
        # Show summary
        print(f"\n{Colors.BLUE}=== Extraction Summary ==={Colors.ENDC}")
        log(f"Source: {args.input_file}")
        log(f"Output: {actor_output}")
        log("Files created:")
        
        for file in os.listdir(actor_output):
            if file.endswith('.ail'):
                print(f"  {Colors.GREEN}- {file}{Colors.ENDC}")
    else:
        error("Extraction failed")
        sys.exit(1)

if __name__ == "__main__":
    main()